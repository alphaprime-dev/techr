import assert from 'node:assert/strict'
import { once } from 'node:events'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import { Worker } from 'node:worker_threads'
import { catalog } from './catalog.mjs'
import * as api from './dist/index.js'

const read = path => readFileSync(new URL(path, import.meta.url), 'utf8')
const index = { open: 1, high: 2, low: 3, close: 4, volume: 5, tradingValue: 6, first: 4, second: 1 }

function fixture(symbol) {
  const rows = JSON.parse(read(`../data/${symbol}.json`))
  const columns = Object.fromEntries(Object.entries(index).map(([name, i]) =>
    [name, Float64Array.from(rows, row => row[i])]))
  columns.periods = Float64Array.from(rows, (_, i) => 2 + i % 29)
  return columns
}

const tsla = fixture('TSLA')
const gapped = fixture('005930')
for (const column of Object.values(gapped)) {
  column[0] = NaN
  column[1] = NaN
  column[180] = Infinity
  column[181] = -Infinity
}
gapped.high[245] = NaN
gapped.volume[300] = NaN

const singleInput = (keys, readColumn) => readColumn(keys[0])
const multipleInputs = (keys, readColumn) => Object.fromEntries(keys.map(key => [key, readColumn(key)]))
const singleOutput = (_, result) => [result]
const multipleOutputs = (keys, result) => keys.map(key => result[key])

function checkValue(actual, expected, context) {
  assert.equal(typeof actual, 'number', context)
  assert.ok(Object.is(actual, expected) ||
    Math.abs(actual - expected) <= 1e-8 + 1e-10 * Math.abs(expected),
    `${context}: ${actual} vs ${expected}`)
}

for (const { name, stream, inputs: columnsIn, outputs: fields } of catalog) {
  const keys = columnsIn.map(column => column.name)
  const batch = api[name]
  const inputs = { 1: singleInput }[keys.length] ?? multipleInputs
  const columns = { 1: singleOutput }[fields.length] ?? multipleOutputs
  const State = api.stream[stream]

  test(`${name} preserves history and current values through previews, gaps and reset`, t => {
    const state = new State()
    t.after(() => state.free())
    const offsets = { leadingSpanA: state.displacement, leadingSpanB: state.displacement }
    const fromEnd = { laggingSpan: state.displacement }
    const newest = (line, j) => line[line.length - 1 - (fromEnd[fields[j]] ?? 0)] ?? NaN
    for (const data of [tsla, gapped]) {
      const history = n => inputs(keys, key => data[key].subarray(0, n))
      const point = i => inputs(keys, key => data[key][i])
      const n = data.close.length
      const expected = columns(fields, batch(history(n)))
      const initialized = columns(fields, state.initialize(history(n)))
      for (const [j, field] of fields.entries()) {
        assert.ok(expected[j] instanceof Float64Array)
        assert.equal(expected[j].length, n + (offsets[field] ?? 0))
        assert.ok(initialized[j] instanceof Float64Array)
        assert.equal(initialized[j].length, expected[j].length)
        initialized[j].forEach((value, i) => checkValue(value, expected[j][i], `${field} initialized row ${i}`))
      }
      state.reset()
      const gap = inputs(keys, () => NaN)
      for (let i = 0; i < n; i++) {
        // Short-history seeds and displaced lines depend on the available prefix.
        const latest = columns(fields, batch(history(i + 1))).map(newest)
        const bar = point(i)
        state.preview(gap)
        const preview = columns(fields, state.preview(bar))
        const committed = columns(fields, state.commit(bar))
        for (const [j, field] of fields.entries()) {
          const label = `${name}.${field} row ${i}`
          checkValue(preview[j], latest[j], label)
          checkValue(committed[j], latest[j], label)
        }
      }
      state.initialize(history(n - 1))
      const resumed = columns(fields, state.commit(point(n - 1)))
      resumed.forEach((value, j) => checkValue(value, newest(expected[j], j), fields[j]))
    }
  })
}

test('omitted options use indicator defaults and partial options retain other defaults', () => {
  const { high, low, close } = tsla
  const bars = { high, low, close }
  assert.deepEqual(api.ema(close), api.ema(close, { period: 30 }))
  assert.deepEqual(api.atr(bars), api.atr(bars, { period: 14 }))
  assert.deepEqual(api.rsi(close), api.rsi(close, { period: 14, signalPeriod: 9 }))
  assert.deepEqual(api.macd(close), api.macd(close, { fastPeriod: 12, slowPeriod: 26, signalPeriod: 9 }))
  assert.deepEqual(api.rsi(close, { period: 7 }), api.rsi(close, { period: 7, signalPeriod: 9 }))
  assert.ok(api.ema(close, { period: 0 }).every(Number.isNaN))
})

test('indicator defaults match Polars when options are omitted', () => {
  const { close } = tsla
  const periods = { er: 10, rma: 30, cti: 20, fosc: 5, vhf: 28, median: 30, percentile: 100, percentrank: 100, vidya: 12 }
  for (const [name, period] of Object.entries(periods)) {
    assert.deepEqual(api[name](close), api[name](close, { period }), name)
  }
  // Override one lag because swapping the two default lags leaves their sum unchanged.
  assert.deepEqual(api.coppock(close, { roc1Period: 7 }), api.coppock(close, { roc1Period: 7, roc2Period: 14 }))
  assert.deepEqual(api.coppock(close, { roc2Period: 7 }), api.coppock(close, { roc1Period: 11, roc2Period: 7 }))
})

test('moving average selectors and grouped options preserve explicit overrides', t => {
  const { close, high, low } = tsla
  assert.deepEqual(api.ma(close, { period: 5, maType: 1 }), api.ema(close, { period: 5 }))
  assert.deepEqual(api.ma(close, { period: 5, maType: 16 }), api.ssf(close, { period: 5 }))
  assert.throws(() => api.ma(close, { maType: 17 }), RangeError)
  assert.throws(() => new api.stream.MACDEXT({ slowMaType: 256 }), RangeError)
  const state = new api.stream.ALLIGATOR({ jawPeriod: 5 })
  t.after(() => state.free())
  const history = state.initialize({ high, low })
  assert.deepEqual(history, api.alligator({ high, low }, { jawPeriod: 5, teethPeriod: 8, lipsPeriod: 5 }))
  assert.equal(history.jaw.findIndex(Number.isFinite), 7)
  assert.deepEqual(history.jaw, history.lips)
})

test('EMA keeps valid zeros and resumes after non-finite prices', t => {
  const prices = [0, 0, Infinity, -Infinity, NaN, 3]
  const expected = new Float64Array([NaN, 0, NaN, NaN, NaN, 2])
  const state = new api.stream.EMA({ period: 2 })
  t.after(() => state.free())
  assert.deepEqual(api.ema(prices, { period: 2 }), expected)
  assert.deepEqual(state.initialize(prices), expected)
  assert.equal(state.preview(5), 4)
  assert.equal(state.commit(8), 6)
  state.reset()
  assert.ok(Number.isNaN(state.commit(0)))
  assert.equal(state.commit(3), 1.5)
})

test('VWAP accepts omitted trading value and prefers a supplied amount', t => {
  const bars = { high: [12], low: [8], close: [10], volume: [2] }
  const state = new api.stream.VWAP()
  t.after(() => state.free())
  assert.deepEqual(api.vwap(bars), new Float64Array([10]))
  assert.deepEqual(state.initialize(bars), new Float64Array([10]))
  const point = { high: 14, low: 10, close: 12, volume: 2 }
  assert.equal(state.preview(point), 11)
  assert.equal(state.commit({ ...point, tradingValue: 26 }), 11.5)
})

test('invalid periods and mismatched input lengths fail before calculation', () => {
  for (const period of [-1, 1.5, NaN, Infinity, 2 ** 32]) {
    assert.throws(() => api.ema([1], { period }))
    assert.throws(() => new api.stream.EMA({ period }))
  }
  assert.throws(() => api.atr({ high: [3], low: [1], close: [] }))
})

test('free releases a stream without invalidating its returned arrays', () => {
  const state = new api.stream.EMA({ period: 1 })
  const history = state.initialize([1, 2, 3])
  state.free()
  state.free()
  assert.throws(() => state.commit(4))
  assert.deepEqual(history, new Float64Array([1, 2, 3]))
})

test('WASM memory plateaus during sustained previews and explicit disposal', async () => {
  const { memory } = await (await import('./dist/native.js')).default()
  function exercise() {
    for (let i = 0; i < 100; i++) {
      const state = new api.stream.RSI()
      state.initialize(tsla.close)
      for (let j = 0; j < 100; j++) {
        state.preview(j)
        state.commit(j + 1)
      }
      state.free()
    }
    return memory.buffer.byteLength
  }
  const warm = exercise()
  assert.equal(exercise(), warm)
})

for (const [label, source] of [
  ['the default URL', undefined],
  ['a resolved file URL string', import.meta.resolve('techr/native_bg.wasm')],
]) {
  test(`a Worker can retry manual initialization with ${label}`, async t => {
    const worker = new Worker(`
      const { parentPort, workerData } = require('node:worker_threads')
      const assert = require('node:assert/strict')
      import(workerData.entry).then(async ({ init, ema }) => {
        assert.throws(() => ema([1]))
        await assert.rejects(init(new Uint8Array([0])))
        assert.throws(() => ema([1]))
        const loading = init(workerData.source)
        assert.equal(init(), loading)
        await loading
        parentPort.postMessage(ema([1, 2, 3], { period: 2 }))
      })
    `, { eval: true, workerData: { entry: import.meta.resolve('techr/manual'), source } })
    t.after(() => worker.terminate())
    const [values] = await once(worker, 'message')
    assert.deepEqual(values, new Float64Array([NaN, 1.5, 2.5]))
  })
}

test('equal-period MACD fills earlier values with zero once the window is full', t => {
  const state = new api.stream.MACD({ fastPeriod: 2, slowPeriod: 2 })
  t.after(() => state.free())
  assert.ok(Number.isNaN(state.commit(10).macd))
  assert.deepEqual(state.initialize([10, 11]).macd, new Float64Array([0, 0]))
})

for (const key of ['NVI', 'PVI']) {
  test(`${key} restores the first index value when two bars are loaded`, t => {
    const state = new api.stream[key]()
    t.after(() => state.free())
    const line = key.toLowerCase()
    assert.ok(Number.isNaN(state.commit({ close: 10, volume: 100 })[line]))
    const history = state.initialize({ close: [10, 12], volume: [100, 80] })
    assert.equal(history[line][0], 1000)
  })
}

test('Ichimoku restores earlier values when history reaches the base period', t => {
  const state = new api.stream.ICHIMOKU({ baseLinePeriod: 3, conversionLinePeriod: 2, leadingSpanBPeriod: 2 })
  t.after(() => state.free())
  state.commit({ high: 4, low: 2, close: 3 })
  const second = state.commit({ high: 6, low: 4, close: 5 })
  assert.ok(Number.isNaN(second.conversionLine))
  assert.ok(Number.isNaN(second.leadingSpanB))
  const history = state.initialize({ high: [4, 6, 8], low: [2, 4, 6], close: [3, 5, 7] })
  assert.equal(history.conversionLine[1], 4)
  assert.equal(history.leadingSpanB[1 + state.displacement], 4)
})

test('Ichimoku assigns the new close to the displaced lagging span', t => {
  const state = new api.stream.ICHIMOKU({ baseLinePeriod: 2, conversionLinePeriod: 2, leadingSpanBPeriod: 2 })
  t.after(() => state.free())
  state.commit({ high: 2, low: 0, close: 1 })
  assert.equal(state.displacement, 1)
  assert.equal(state.commit({ high: 3, low: 1, close: 2 }).laggingSpan, 2)
})

test('EMA accepts columns from another realm and masks overflowing output', () => {
  const prices = runInNewContext('new Float64Array([1, 3, 5])')
  assert.deepEqual(api.ema(prices, { period: 2 }), new Float64Array([NaN, 2, 4]))
  assert.ok(Number.isNaN(api.ema([Number.MAX_VALUE, Number.MAX_VALUE], { period: 2 })[1]))
})
