import { execFileSync } from 'node:child_process'
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

process.chdir(fileURLToPath(new URL('.', import.meta.url)))
const target = 'wasm32-unknown-unknown'
execFileSync('cargo', ['build', '-p', 'techr-wasm', '--target', target, '--release'], { stdio: 'inherit' })
const binary = join(process.env.CARGO_TARGET_DIR ?? '../target', target, 'release', 'techr_wasm.wasm')
mkdirSync('dist', { recursive: true })
execFileSync('wasm-bindgen', [
  '--target', 'web', '--out-name', 'native', '--out-dir', 'dist',
  '--remove-name-section', '--no-typescript', '--omit-default-module-path', binary,
], { stdio: 'inherit' })

const camel = key => key.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase())
const fields = text => text ? text.split(',').map(camel) : []
function shape(keys, type) {
  if (keys.length === 1) return type
  return '{ ' + keys.map(key => key + (key === 'tradingValue' ? '?' : '') + ': ' + type).join('; ') + ' }'
}

const js = [
  "import * as native from './native.js'",
  "import { indicator } from './runtime.js'",
  "export { init } from './runtime.js'",
]
const types = [
  'export type Column = number[] | Float64Array',
  'export function init(source?: URL | string | ArrayBuffer | Uint8Array): Promise<void>',
]
const classes = []
const streams = []
for (const row of readFileSync('indicators.txt', 'utf8').trim().split(/\r?\n/)) {
  const [key, rust, columns, settings, results] = row.split('|')
  const name = key === 'var' ? 'variance' : camel(key)
  const stream = key.toUpperCase()
  const inputs = fields(columns)
  const options = fields(settings)
  const outputs = fields(results)
  const args = ['native.' + rust, JSON.stringify(inputs), JSON.stringify(options)]
  if (outputs.length > 1) {
    const props = outputs.map((key, i) => key + ': values[' + i + ']')
    args.push('values => ({ ' + props.join(', ') + ' })')
  }
  js.push(`const ${rust} = indicator(${args.join(', ')})`)
  js.push(`export const ${name} = ${rust}.batch`)
  streams.push(`  ${stream}: ${rust}.Stream`)

  const config = options.length
    ? 'options?: { ' + options.map(key => key.replace('!', '') + '?: number').join('; ') + ' }'
    : ''
  const history = shape(inputs, 'Column')
  const rowType = shape(inputs, 'number')
  const series = shape(outputs, 'Float64Array')
  const point = shape(outputs, 'number')
  types.push(`export function ${name}(input: ${history}${config && ', ' + config}): ${series}`)
  classes.push(`  class ${stream} {
    constructor(${config})${key === 'ichimoku' ? '\n    readonly displacement: number' : ''}
    initialize(input: ${history}): ${series}
    preview(input: ${rowType}): ${point}
    commit(input: ${rowType}): ${point}
    reset(): void
    free(): void
  }`)
}

js.push(`export const stream = {\n${streams.join(',\n')}\n}`)
types.push(`export namespace stream {\n${classes.join('\n')}\n}`)
writeFileSync('dist/manual.js', js.join('\n') + '\n')
writeFileSync('dist/manual.d.ts', types.join('\n') + '\n')
writeFileSync('dist/index.d.ts', "export * from './manual.js'\n")
copyFileSync('runtime.js', 'dist/runtime.js')
copyFileSync('index.js', 'dist/index.js')
copyFileSync('../LICENSE', 'dist/LICENSE')
