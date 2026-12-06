// Loads the native module built by `rust-anything build`.
const native = require('./validator_bridge.node')

// Structured values cross as JSON text. JSON has no `undefined`, NaN, -0, bigint, Date, Map, Set
// or bytes, and Rust strings no lone surrogates: those travel as one-key marker objects
// (`{"$undefined": true}`, `{"$num": "NaN"}`, `{"$map": [[k, v]]}`, `{"$bytes": [...]}`, ...),
// the same markers recordings use. Plain marker-shaped objects are escaped under `$object`.
const MARKERS = ['$undefined', '$utf16', '$num', '$bigint', '$date', '$bytes', '$buffer', '$map', '$set', '$object']
const single = (v, key) => Object.keys(v).length === 1 && key in v
const looksLikeMarker = v => {
  const keys = Object.keys(v)
  return keys.length === 1 && MARKERS.includes(keys[0])
}
const enc = (v, key = '', skipToJson = false) => {
  if (v === undefined) return { $undefined: true }
  if (typeof v === 'bigint') return { $bigint: String(v) }
  if (typeof v === 'number') return Number.isFinite(v) && !Object.is(v, -0) ? v : { $num: Object.is(v, -0) ? '-0' : String(v) }
  if (typeof v === 'string' && !v.isWellFormed()) return { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
  if (v === null || typeof v !== 'object') return v
  if (Array.isArray(v)) return v.map((x, i) => enc(x, String(i)))
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() }
  if (typeof Buffer !== 'undefined' && Buffer.isBuffer(v)) return { $buffer: Array.from(v) }
  if (v instanceof Uint8Array) return { $bytes: Array.from(v) }
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [enc(k), enc(x)]) }
  if (v instanceof Set) return { $set: [...v].map(x => enc(x)) }
  if (!skipToJson && typeof v.toJSON === 'function') return enc(v.toJSON(key), key, true)
  const plain = Object.fromEntries(
    Object.entries(v)
      .filter(([, x]) => typeof x !== 'function')
      .map(([k, x]) => [k, enc(x, k)])
  )
  return looksLikeMarker(plain) ? { $object: plain } : plain
}
const encode = v => JSON.stringify(enc(v))
const revive = v => Array.isArray(v) ? v.map(revive)
  : v !== null && typeof v === 'object'
    ? (single(v, '$object') && v.$object !== null && typeof v.$object === 'object' && !Array.isArray(v.$object)
        ? Object.fromEntries(Object.entries(v.$object).map(([k, x]) => [k, revive(x)]))
      : single(v, '$undefined') ? undefined
      : single(v, '$utf16') ? fromUnits(v.$utf16)
      : single(v, '$num') ? Number(v.$num)
      : single(v, '$bigint') ? BigInt(v.$bigint)
      : single(v, '$date') ? new Date(v.$date)
      : single(v, '$bytes') ? Uint8Array.from(v.$bytes)
      : single(v, '$buffer') ? Buffer.from(v.$buffer)
      : single(v, '$map') ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : single(v, '$set') ? new Set(v.$set.map(revive))
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v
// Most results carry no marker: skip the walk unless the text has one.
const decode = text => {
  const value = JSON.parse(text)
  return text.includes('"$') ? revive(value) : value
}
const fromUnits = (units) => {
  let out = ''
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192))
  return out
}

module.exports = { ...native }
const specs = {
  toDate: [[1], 'raw', false],
  toFloat: [[1], 'raw', false],
  toInt: [[1, 1], 'raw', false],
  toBoolean: [[1, 1], 'raw', false],
  equals: [[1, 1], 'raw', false],
  contains: [[1, 1, 1], 'raw', false],
  matches: [[1, 1, 1], 'raw', false],
  isEmail: [[1, 1], 'raw', false],
  isURL: [[1, 1], 'raw', false],
  isMACAddress: [[1, 1], 'raw', false],
  isIP: [[1, 1], 'raw', false],
  isIPRange: [[1, 1], 'raw', false],
  isFQDN: [[1, 1], 'raw', false],
  isBoolean: [[1, 1], 'raw', false],
  isIBAN: [[1, 1], 'raw', false],
  isBIC: [[1], 'raw', false],
  isAbaRouting: [[1], 'raw', false],
  isAlpha: [[1, 1, 1], 'raw', false],
  isAlphanumeric: [[1, 1, 1], 'raw', false],
  isNumeric: [[1, 1], 'raw', false],
  isPassportNumber: [[1, 1], 'raw', false],
  isPort: [[1], 'raw', false],
  isLowercase: [[1], 'raw', false],
  isUppercase: [[1], 'raw', false],
  isAscii: [[1], 'raw', false],
  isFullWidth: [[1], 'raw', false],
  isHalfWidth: [[1], 'raw', false],
  isVariableWidth: [[1], 'raw', false],
  isMultibyte: [[1], 'raw', false],
  isSemVer: [[1], 'raw', false],
  isSurrogatePair: [[1], 'raw', false],
  isInt: [[1, 1], 'raw', false],
  isIMEI: [[1, 1], 'raw', false],
  isFloat: [[1, 1], 'raw', false],
  isDecimal: [[1, 1], 'raw', false],
  isHexadecimal: [[1], 'raw', false],
  isOctal: [[1], 'raw', false],
  isDivisibleBy: [[1, 1], 'raw', false],
  isHexColor: [[1, 1], 'raw', false],
  isRgbColor: [[1, 1], 'raw', false],
  isHSL: [[1], 'raw', false],
  isISRC: [[1], 'raw', false],
  isMD5: [[1], 'raw', false],
  isHash: [[1, 1], 'raw', false],
  isJWT: [[1], 'raw', false],
  isJSON: [[1, 1], 'raw', false],
  isEmpty: [[1, 1], 'raw', false],
  isLength: [[1, 1, 1], 'raw', false],
  isLocale: [[1], 'raw', false],
  isByteLength: [[1, 1, 1], 'raw', false],
  isULID: [[1], 'raw', false],
  isUUID: [[1, 1], 'raw', false],
  isMongoId: [[1], 'raw', false],
  isAfter: [[1, 1], 'raw', false],
  isBefore: [[1, 1], 'raw', false],
  isIn: [[1, 1], 'raw', false],
  isLuhnNumber: [[1], 'raw', false],
  isCreditCard: [[1, 1], 'raw', false],
  isIdentityCard: [[1, 1], 'raw', false],
  isEAN: [[1], 'raw', false],
  isISIN: [[1], 'raw', false],
  isISBN: [[1, 1], 'raw', false],
  isISSN: [[1, 1], 'raw', false],
  isMobilePhone: [[1, 1, 1], 'raw', false],
  isPostalCode: [[1, 1], 'raw', false],
  isEthereumAddress: [[1], 'raw', false],
  isCurrency: [[1, 1], 'raw', false],
  isBtcAddress: [[1], 'raw', false],
  isISO6346: [[1], 'raw', false],
  isISO6391: [[1], 'raw', false],
  isISO8601: [[1, 1], 'raw', false],
  isISO15924: [[1], 'raw', false],
  isRFC3339: [[1], 'raw', false],
  isISO31661Alpha2: [[1, 1], 'raw', false],
  isISO31661Alpha3: [[1, 1], 'raw', false],
  isISO31661Numeric: [[1], 'raw', false],
  isISO4217: [[1], 'raw', false],
  isBase32: [[1, 1], 'raw', false],
  isBase58: [[1], 'raw', false],
  isBase64: [[1, 1], 'raw', false],
  isDataURI: [[1], 'raw', false],
  isMagnetURI: [[1], 'raw', false],
  isMailtoURI: [[1, 1], 'raw', false],
  isMimeType: [[1], 'raw', false],
  isLatLong: [[1, 1], 'raw', false],
  ltrim: [[1, 1], 'raw', false],
  rtrim: [[1, 1], 'raw', false],
  trim: [[1, 1], 'raw', false],
  escape: [[1], 'raw', false],
  unescape: [[1], 'raw', false],
  stripLow: [[1, 1], 'raw', false],
  whitelist: [[1, 1], 'raw', false],
  blacklist: [[1, 1], 'raw', false],
  isWhitelisted: [[1, 1], 'raw', false],
  normalizeEmail: [[1, 1], 'json', false],
  isSlug: [[1], 'raw', false],
  isStrongPassword: [[1, 1], 'json', false],
  isTaxID: [[1, 1], 'raw', false],
  isDate: [[1, 1], 'raw', false],
  isTime: [[1, 1], 'raw', false],
  isLicensePlate: [[1, 1], 'raw', false],
  isVAT: [[1, 1], 'raw', false],
}
const classes = {

}
const convert = result => result === 'json' ? decode : result === 'units' ? fromUnits : x => x
// An omitted structured argument is `undefined`, not a missing value.
const prepare = (a, structured) => Array.from({ length: Math.max(a.length, structured.length) }, (_, i) => structured[i] ? encode(a[i]) : a[i])
// Functions: [structured arguments, result kind, async].
for (const [name, [structured, result, isAsync]] of Object.entries(specs)) {
  const call = native[name]
  const out = convert(result)
  module.exports[name] = isAsync
    ? async (...a) => out(await call(...prepare(a, structured)))
    : (...a) => out(call(...prepare(a, structured)))
}
// Classes: a JS class around the native one, converting arguments and results.
const INNER = Symbol('native')
for (const [name, [ctor, methods]] of Object.entries(classes)) {
  const Native = native[name]
  const Wrapped = { [name]: class { constructor(...a) { this[INNER] = new Native(...prepare(a, ctor)) } } }[name]
  for (const [method, [structured, result]] of Object.entries(methods)) {
    const out = convert(result)
    Wrapped.prototype[method] = function (...a) { return out(this[INNER][method](...prepare(a, structured))) }
  }
  module.exports[name] = Wrapped
}
const effects = {

}
const kindOf = v => Array.isArray(v) ? 'array' : v instanceof Map ? 'map' : v instanceof Set ? 'set'
  : v instanceof Date ? 'date' : ArrayBuffer.isView(v) ? 'typed'
  : v !== null && typeof v === 'object' ? 'object' : 'value'
const merge = (old, fresh) => kindOf(old) !== 'value' && kindOf(old) === kindOf(fresh) && copyBack(old, fresh) ? old : fresh
const copyBack = (target, source) => {
  switch (kindOf(target)) {
    case 'array':
      target.length = source.length
      for (let i = 0; i < source.length; i++) target[i] = merge(target[i], source[i])
      return true
    case 'object': {
      const keys = Object.keys(source)
      const same = Object.keys(target).length === keys.length && Object.keys(target).every((k, i) => k === keys[i])
      const old = { ...target }
      if (!same) for (const k of Object.keys(target)) delete target[k]
      for (const k of keys) target[k] = merge(old[k], source[k])
      return true
    }
    case 'map': {
      const old = new Map(target)
      target.clear()
      for (const [k, v] of source) target.set(k, merge(old.get(k), v))
      return true
    }
    case 'set':
      target.clear()
      for (const v of source) target.add(v)
      return true
    case 'date':
      target.setTime(source.getTime())
      return true
    case 'typed':
      if (target.length !== source.length) return false
      for (let i = 0; i < source.length; i++) target[i] = source[i]
      return true
  }
  return false
}
for (const [name, [structured, changed, isAsync]] of Object.entries(effects)) {
  const call = native[name]
  const finish = (a, text) => {
    const r = decode(text)
    for (const i of changed) if (r.after[i] !== undefined || String(i) in r.after) copyBack(a[i], r.after[i])
    if (r.stdout) process.stdout.write(r.stdout)
    if (r.error !== null) throw new Error(r.error)
    return r.ret
  }
  module.exports[name] = isAsync
    ? async (...a) => finish(a, await call(...prepare(a, structured)))
    : (...a) => finish(a, call(...prepare(a, structured)))
}

// The binary wire (see rust-anything's `wire.rs`): arguments are written into `wIn`, results read
// from `wOut`; both are registered with the native module once.
let wIn = new Uint8Array(1 << 16), wOut = new Uint8Array(1 << 16)
// Its own ArrayBuffer: Bun (JavaScriptCore) may relocate a small typed array whose `.buffer`
// nobody read, and Rust then reads a length of 0 and reports `wire data ended early`.
const wLen = new Uint32Array(new ArrayBuffer(8))
let iv = new DataView(wIn.buffer), ov = new DataView(wOut.buffer), at = 0, p = 0
native.rustAnythingWireInit(wIn, wOut, wLen)
const regrow = () => native.rustAnythingWireInit(wIn, wOut, wLen)
// Runs a wire function; a result larger than `wOut` is fetched once `wOut` has grown.
const wireCall = fn => {
  if (wLen[1] !== 1) regrow()
  wLen[0] = at
  const n = fn()
  if (Number.isNaN(n)) return false
  if (n === Infinity) {
    p = 0
    throw new Error(rStr())
  }
  if (n < 0) {
    wOut = new Uint8Array(Math.max(wOut.length * 2, -n))
    ov = new DataView(wOut.buffer)
    native.rustAnythingWireInit(wIn, wOut, wLen)
    native.rustAnythingWireFlush()
  }
  p = 0
  return true
}

let busy = false
const need = n => {
  if (at + n <= wIn.length) return
  const grown = new Uint8Array(Math.max(wIn.length * 2, at + n))
  grown.set(wIn)
  wIn = grown
  iv = new DataView(wIn.buffer)
  regrow()
}
const wU8 = v => { need(1); iv.setUint8(at++, v) }
const wU32 = v => { need(4); iv.setUint32(at, v, true); at += 4 }
const wF64 = v => { need(8); iv.setFloat64(at, v, true); at += 8 }
const wUnits = s => {
  need(4 + 2 * s.length)
  iv.setUint32(at, s.length, true)
  at += 4
  for (let i = 0; i < s.length; i++) { iv.setUint16(at, s.charCodeAt(i), true); at += 2 }
}
const wStr = s => { wU8(4); wUnits(s) }
const wDyn = v => {
  switch (typeof v) {
    case 'undefined': wU8(0); return true
    case 'boolean': wU8(v ? 3 : 2); return true
    case 'number': wU8(4); wF64(v); return true
    case 'string': wU8(5); wUnits(v); return true
    case 'object':
      if (v === null) { wU8(1); return true }
      if (Array.isArray(v)) {
        wU8(6); wU32(v.length)
        for (let i = 0; i < v.length; i++) if (!wDyn(v[i])) return false
        return true
      }
      if (Object.getPrototypeOf(v) !== Object.prototype && Object.getPrototypeOf(v) !== null) return false
      {
        const keys = Object.keys(v)
        wU8(7); wU32(keys.length)
        for (const k of keys) { wUnits(k); if (!wDyn(v[k])) return false }
        return true
      }
  }
  return false
}
const rU8 = () => ov.getUint8(p++)
const rU32 = () => { const v = ov.getUint32(p, true); p += 4; return v }
const rF64 = () => { const v = ov.getFloat64(p, true); p += 8; return v }
// ignoreBOM: a leading U+FEFF is part of the string, not a byte-order mark.
const utf16 = new TextDecoder('utf-16le', { ignoreBOM: true })
const rUnits = (wellFormed) => {
  const n = rU32()
  let s
  if (n > 24 && wellFormed) s = utf16.decode(wOut.subarray(p, p + 2 * n))
  else {
    s = ''
    for (let i = 0; i < n; i++) s += String.fromCharCode(ov.getUint16(p + 2 * i, true))
  }
  p += 2 * n
  return s
}
// Tag 1: a string from Rust (well-formed); 4: raw code units, lone surrogates included.
const rStr = () => rUnits(rU8() === 1)
const rDyn = () => {
  switch (rU8()) {
    case 0: return undefined
    case 1: return null
    case 2: return false
    case 3: return true
    case 4: return rF64()
    case 5: return rUnits(false)
    case 6: { const n = rU32(); const a = new Array(n); for (let i = 0; i < n; i++) a[i] = rDyn(); return a }
    case 7: { const n = rU32(); const o = {}; for (let i = 0; i < n; i++) { const k = rUnits(false); put(o, k, rDyn()) } return o }
  }
}
const put = (o, k, v) => {
  if (k === '__proto__') Object.defineProperty(o, k, { value: v, writable: true, enumerable: true, configurable: true })
  else o[k] = v
}

// `toDate`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.toDate
const call = native.toDateWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
{
const g0 = rU8()
if (g0 === 0) t = undefined
else if (g0 === 2) t = null
else {
t = rF64()
}
}
return t
}
module.exports.toDate = function toDate (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `toFloat`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.toFloat
const call = native.toFloatWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rF64()
return t
}
module.exports.toFloat = function toFloat (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `toInt`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.toInt
const call = native.toIntWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rF64()
return t
}
module.exports.toInt = function toInt (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `toBoolean`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.toBoolean
const call = native.toBooleanWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.toBoolean = function toBoolean (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `equals`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.equals
const call = native.equalsWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.equals = function equals (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `contains`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.contains
const call = native.containsWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.contains = function contains (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `matches`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.matches
const call = native.matchesWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.matches = function matches (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isEmail`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isEmail
const call = native.isEmailWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isEmail = function isEmail (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isURL`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isURL
const call = native.isURLWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isURL = function isURL (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMACAddress`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMACAddress
const call = native.isMACAddressWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMACAddress = function isMACAddress (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isIP`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isIP
const call = native.isIPWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isIP = function isIP (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isIPRange`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isIPRange
const call = native.isIPRangeWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isIPRange = function isIPRange (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isFQDN`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isFQDN
const call = native.isFQDNWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isFQDN = function isFQDN (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isBoolean`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isBoolean
const call = native.isBooleanWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isBoolean = function isBoolean (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isIBAN`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isIBAN
const call = native.isIBANWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isIBAN = function isIBAN (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isBIC`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isBIC
const call = native.isBICWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isBIC = function isBIC (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isAbaRouting`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isAbaRouting
const call = native.isAbaRoutingWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isAbaRouting = function isAbaRouting (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isAlpha`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isAlpha
const call = native.isAlphaWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isAlpha = function isAlpha (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isAlphanumeric`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isAlphanumeric
const call = native.isAlphanumericWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isAlphanumeric = function isAlphanumeric (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isNumeric`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isNumeric
const call = native.isNumericWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isNumeric = function isNumeric (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isPassportNumber`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isPassportNumber
const call = native.isPassportNumberWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isPassportNumber = function isPassportNumber (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isPort`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isPort
const call = native.isPortWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isPort = function isPort (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isLowercase`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isLowercase
const call = native.isLowercaseWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isLowercase = function isLowercase (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isUppercase`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isUppercase
const call = native.isUppercaseWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isUppercase = function isUppercase (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isAscii`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isAscii
const call = native.isAsciiWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isAscii = function isAscii (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isFullWidth`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isFullWidth
const call = native.isFullWidthWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isFullWidth = function isFullWidth (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isHalfWidth`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isHalfWidth
const call = native.isHalfWidthWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isHalfWidth = function isHalfWidth (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isVariableWidth`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isVariableWidth
const call = native.isVariableWidthWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isVariableWidth = function isVariableWidth (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMultibyte`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMultibyte
const call = native.isMultibyteWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMultibyte = function isMultibyte (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isSemVer`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isSemVer
const call = native.isSemVerWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isSemVer = function isSemVer (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isSurrogatePair`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isSurrogatePair
const call = native.isSurrogatePairWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isSurrogatePair = function isSurrogatePair (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isInt`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isInt
const call = native.isIntWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isInt = function isInt (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isIMEI`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isIMEI
const call = native.isIMEIWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isIMEI = function isIMEI (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isFloat`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isFloat
const call = native.isFloatWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isFloat = function isFloat (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isDecimal`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isDecimal
const call = native.isDecimalWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isDecimal = function isDecimal (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isHexadecimal`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isHexadecimal
const call = native.isHexadecimalWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isHexadecimal = function isHexadecimal (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isOctal`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isOctal
const call = native.isOctalWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isOctal = function isOctal (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isDivisibleBy`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isDivisibleBy
const call = native.isDivisibleByWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isDivisibleBy = function isDivisibleBy (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isHexColor`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isHexColor
const call = native.isHexColorWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isHexColor = function isHexColor (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isRgbColor`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isRgbColor
const call = native.isRgbColorWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isRgbColor = function isRgbColor (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isHSL`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isHSL
const call = native.isHSLWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isHSL = function isHSL (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISRC`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISRC
const call = native.isISRCWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISRC = function isISRC (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMD5`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMD5
const call = native.isMD5Wire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMD5 = function isMD5 (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isHash`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isHash
const call = native.isHashWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isHash = function isHash (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isJWT`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isJWT
const call = native.isJWTWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isJWT = function isJWT (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isJSON`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isJSON
const call = native.isJSONWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isJSON = function isJSON (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isEmpty`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isEmpty
const call = native.isEmptyWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isEmpty = function isEmpty (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isLength`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isLength
const call = native.isLengthWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isLength = function isLength (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isLocale`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isLocale
const call = native.isLocaleWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isLocale = function isLocale (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isByteLength`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isByteLength
const call = native.isByteLengthWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isByteLength = function isByteLength (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isULID`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isULID
const call = native.isULIDWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isULID = function isULID (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isUUID`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isUUID
const call = native.isUUIDWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isUUID = function isUUID (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMongoId`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMongoId
const call = native.isMongoIdWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMongoId = function isMongoId (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isAfter`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isAfter
const call = native.isAfterWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isAfter = function isAfter (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isBefore`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isBefore
const call = native.isBeforeWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isBefore = function isBefore (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isIn`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isIn
const call = native.isInWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isIn = function isIn (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isLuhnNumber`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isLuhnNumber
const call = native.isLuhnNumberWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isLuhnNumber = function isLuhnNumber (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isCreditCard`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isCreditCard
const call = native.isCreditCardWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isCreditCard = function isCreditCard (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isIdentityCard`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isIdentityCard
const call = native.isIdentityCardWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isIdentityCard = function isIdentityCard (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isEAN`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isEAN
const call = native.isEANWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isEAN = function isEAN (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISIN`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISIN
const call = native.isISINWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISIN = function isISIN (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISBN`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISBN
const call = native.isISBNWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISBN = function isISBN (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISSN`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISSN
const call = native.isISSNWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISSN = function isISSN (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMobilePhone`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMobilePhone
const call = native.isMobilePhoneWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMobilePhone = function isMobilePhone (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isPostalCode`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isPostalCode
const call = native.isPostalCodeWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isPostalCode = function isPostalCode (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isEthereumAddress`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isEthereumAddress
const call = native.isEthereumAddressWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isEthereumAddress = function isEthereumAddress (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isCurrency`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isCurrency
const call = native.isCurrencyWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isCurrency = function isCurrency (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isBtcAddress`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isBtcAddress
const call = native.isBtcAddressWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isBtcAddress = function isBtcAddress (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO6346`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO6346
const call = native.isISO6346Wire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO6346 = function isISO6346 (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO6391`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO6391
const call = native.isISO6391Wire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO6391 = function isISO6391 (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO8601`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO8601
const call = native.isISO8601Wire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO8601 = function isISO8601 (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO15924`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO15924
const call = native.isISO15924Wire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO15924 = function isISO15924 (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isRFC3339`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isRFC3339
const call = native.isRFC3339Wire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isRFC3339 = function isRFC3339 (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO31661Alpha2`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO31661Alpha2
const call = native.isISO31661Alpha2Wire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO31661Alpha2 = function isISO31661Alpha2 (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO31661Alpha3`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO31661Alpha3
const call = native.isISO31661Alpha3Wire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO31661Alpha3 = function isISO31661Alpha3 (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO31661Numeric`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO31661Numeric
const call = native.isISO31661NumericWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO31661Numeric = function isISO31661Numeric (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isISO4217`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isISO4217
const call = native.isISO4217Wire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isISO4217 = function isISO4217 (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isBase32`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isBase32
const call = native.isBase32Wire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isBase32 = function isBase32 (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isBase58`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isBase58
const call = native.isBase58Wire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isBase58 = function isBase58 (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isBase64`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isBase64
const call = native.isBase64Wire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isBase64 = function isBase64 (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isDataURI`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isDataURI
const call = native.isDataURIWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isDataURI = function isDataURI (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMagnetURI`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMagnetURI
const call = native.isMagnetURIWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMagnetURI = function isMagnetURI (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMailtoURI`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMailtoURI
const call = native.isMailtoURIWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMailtoURI = function isMailtoURI (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isMimeType`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isMimeType
const call = native.isMimeTypeWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isMimeType = function isMimeType (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isLatLong`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isLatLong
const call = native.isLatLongWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isLatLong = function isLatLong (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `ltrim`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.ltrim
const call = native.ltrimWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.ltrim = function ltrim (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `rtrim`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.rtrim
const call = native.rtrimWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.rtrim = function rtrim (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `trim`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.trim
const call = native.trimWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.trim = function trim (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `escape`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.escape
const call = native.escapeWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.escape = function escape (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `unescape`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.unescape
const call = native.unescapeWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.unescape = function unescape (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `stripLow`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.stripLow
const call = native.stripLowWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.stripLow = function stripLow (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `whitelist`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.whitelist
const call = native.whitelistWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.whitelist = function whitelist (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `blacklist`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.blacklist
const call = native.blacklistWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.blacklist = function blacklist (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isWhitelisted`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isWhitelisted
const call = native.isWhitelistedWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isWhitelisted = function isWhitelisted (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `normalizeEmail`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.normalizeEmail
const call = native.normalizeEmailWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rDyn()
return t
}
module.exports.normalizeEmail = function normalizeEmail (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isSlug`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isSlug
const call = native.isSlugWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isSlug = function isSlug (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isStrongPassword`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isStrongPassword
const call = native.isStrongPasswordWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isStrongPassword = function isStrongPassword (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isTaxID`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isTaxID
const call = native.isTaxIDWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isTaxID = function isTaxID (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isDate`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isDate
const call = native.isDateWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isDate = function isDate (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isTime`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isTime
const call = native.isTimeWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isTime = function isTime (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isLicensePlate`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isLicensePlate
const call = native.isLicensePlateWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isLicensePlate = function isLicensePlate (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isVAT`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isVAT
const call = native.isVATWire
const encode = (a0, a1) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isVAT = function isVAT (a0, a1) {
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `locales`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.locales
const call = native.localesWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.locales = function locales (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of locales has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}
const guards = {

}
const JS_ERRORS = /^(TypeError|RangeError|SyntaxError|ReferenceError|URIError|EvalError): ([\s\S]*)$/
const jsError = e => {
  const message = typeof e?.message === 'string' ? e.message : ''
  const typed = JS_ERRORS.exec(message)
  if (typed) return new globalThis[typed[1]](typed[2])
  if (/Expected$/.test(e?.code)) return Object.assign(new TypeError(message), { code: e.code })
  if (message.startsWith('Rust panic:')) e.code = 'RUST_PANIC'
  return e
}
const illFormed = v => typeof v === 'string' ? !v.isWellFormed() : Array.isArray(v) && v.some(illFormed)
for (const [name, [isAsync, strings]] of Object.entries(guards)) {
  const f = module.exports[name]
  if (typeof f !== 'function') continue
  const check = a => {
    for (const i of strings) {
      if (illFormed(a[i])) throw new TypeError(`argument ${i + 1} of ${name} has a lone surrogate, which a Rust String cannot hold`)
    }
  }
  module.exports[name] = isAsync
    ? { [name]: async function (...a) { check(a); try { return await f(...a) } catch (e) { throw jsError(e) } } }[name]
    : { [name]: function (...a) { check(a); try { return f(...a) } catch (e) { throw jsError(e) } } }[name]
}
