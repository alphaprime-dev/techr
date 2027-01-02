import { readFileSync } from 'node:fs'

const camel = key => key.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase())
const fields = text => text ? text.split(',').map(camel) : []

function parse(row) {
  const [batch, rust, inputs, settings, outputs, ...properties] = row.split('|')
  const [key, name = camel(key)] = batch.split(':')
  // Rust arrays are passed as individually named options in the SDK.
  const options = settings.split(',').filter(Boolean).flatMap(group => {
    const members = group.split('=').at(-1)
    return members.split('+').map(option => {
      const [, field, suffix] = /^(\w+)([!#]?)$/.exec(option)
      return { name: camel(field), kind: suffix === '!' ? 'float' : suffix === '#' ? 'ma' : 'integer' }
    })
  })
  return {
    name, rust, stream: key.toUpperCase(), options, properties,
    inputs: fields(inputs).map(key => ({ name: key.replace(/\?$/, ''), optional: key.endsWith('?') })),
    outputs: fields(outputs),
  }
}

export const catalog = readFileSync(new URL('./indicators.txt', import.meta.url), 'utf8')
  .trim().split(/\r?\n/).map(parse)
