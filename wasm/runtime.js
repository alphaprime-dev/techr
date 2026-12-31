import load from './native.js'

let loading
let ready = false

export function init(source) {
  loading ??= initialize(source).catch(error => {
    loading = undefined
    throw error
  })
  return loading
}

async function initialize(source = new URL('./native_bg.wasm', import.meta.url)) {
  if (typeof source === 'string' && /^file:/i.test(source)) source = new URL(source)
  if (source instanceof URL && source.protocol === 'file:' && globalThis.process?.versions?.node) {
    const fs = 'node:fs/promises'
    const { readFile } = await import(/* @vite-ignore */ fs)
    source = await readFile(source)
  }
  await load({ module_or_path: source })
  ready = true
}

function parameters(keys, options = {}) {
  if (!ready) throw new Error('Call await init() before using techr/manual')
  return keys.map(key => {
    const float = key.endsWith('!')
    const name = float ? key.slice(0, -1) : key
    const value = options[name]
    if (value === undefined) return undefined
    if (!Number.isFinite(value)) throw new TypeError(name + ' must be a finite number')
    if (!float && (!Number.isInteger(value) || value < 0 || value > 1_000_000)) {
      throw new RangeError(name + ' must be an integer between 0 and 1000000')
    }
    if ((name === 'maType' || name.endsWith('MaType')) && value > 16) {
      throw new RangeError(name + ' must be between 0 and 16')
    }
    return value
  })
}

function columns(keys, input) {
  let length
  return keys.map(key => {
    const value = keys.length === 1 ? input : input[key]
    if (key === 'tradingValue' && value === undefined) return undefined
    length ??= value?.length
    if (value?.length !== length) throw new RangeError('Input columns must have the same length')
    if (value instanceof Float64Array) return value
    if (ArrayBuffer.isView(value) && Object.prototype.toString.call(value) === '[object Float64Array]') {
      return value
    }
    if (!Array.isArray(value)) {
      throw new TypeError(key + ' must be a number[] or Float64Array')
    }
    return new Float64Array(value)
  })
}

function points(keys, input) {
  return keys.map(key => {
    const value = keys.length === 1 ? input : input[key]
    if (key === 'tradingValue' && value === undefined) return NaN
    if (typeof value !== 'number') throw new TypeError(key + ' must be a number')
    return value
  })
}

export function indicator(Native, inputs, options, result = value => value) {
  function batch(input, config) {
    const args = parameters(options, config)
    return result(Native.batch(...columns(inputs, input), ...args))
  }

  class Stream {
    #state

    constructor(config) {
      this.#state = new Native(...parameters(options, config))
      if (this.#state.displacement) {
        Object.defineProperty(this, 'displacement', { value: this.#state.displacement() })
      }
    }

    get #active() {
      if (!this.#state) throw new Error('Indicator has been freed')
      return this.#state
    }

    initialize(input) {
      return result(this.#active.initialize(...columns(inputs, input)))
    }

    preview(input) {
      return result(this.#active.preview(...points(inputs, input)))
    }

    commit(input) {
      return result(this.#active.commit(...points(inputs, input)))
    }

    reset() {
      this.#active.reset()
    }

    free() {
      this.#state?.free()
      this.#state = undefined
    }
  }

  return { batch, Stream }
}
