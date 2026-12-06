// Verification surface for rust-anything: one wrapper per validator.js function, forwarding
// every argument. Object arguments after the first are copied first, because validator.js
// writes its defaults into the options object it is given and the Rust crate takes options
// by reference. toDate returns epoch milliseconds (or null) instead of a Date.
import validator from '../index';

function copied(args) {
  return Array.prototype.map.call(args, (a, i) => {
    if (i === 0 || a === null || typeof a !== 'object') return a;
    try { return structuredClone(a); } catch (e) { return a; }
  });
}

/**
 * @param {*} date
 * @returns {?number}
 */
export function toDate(date) {
  const d = validator.toDate(...copied(arguments));
  return d === null ? null : d.getTime();
}

/**
 * @param {*} str
 * @returns {number}
 */
export function toFloat(str) {
  return validator.toFloat(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} radix
 * @returns {number}
 */
export function toInt(str, radix) {
  return validator.toInt(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} strict
 * @returns {boolean}
 */
export function toBoolean(str, strict) {
  return validator.toBoolean(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} comparison
 * @returns {boolean}
 */
export function equals(str, comparison) {
  return validator.equals(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} elem
 * @param {*=} options
 * @returns {boolean}
 */
export function contains(str, elem, options) {
  return validator.contains(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} pattern
 * @param {*=} modifiers
 * @returns {boolean}
 */
export function matches(str, pattern, modifiers) {
  return validator.matches(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isEmail(str, options) {
  return validator.isEmail(...copied(arguments));
}

/**
 * @param {*} url
 * @param {*=} options
 * @returns {boolean}
 */
export function isURL(url, options) {
  return validator.isURL(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isMACAddress(str, options) {
  return validator.isMACAddress(...copied(arguments));
}

/**
 * @param {*} ipAddress
 * @param {*=} options
 * @returns {boolean}
 */
export function isIP(ipAddress, options) {
  return validator.isIP(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} version
 * @returns {boolean}
 */
export function isIPRange(str, version) {
  return validator.isIPRange(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isFQDN(str, options) {
  return validator.isFQDN(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isBoolean(str, options) {
  return validator.isBoolean(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isIBAN(str, options) {
  return validator.isIBAN(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isBIC(str) {
  return validator.isBIC(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isAbaRouting(str) {
  return validator.isAbaRouting(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} locale
 * @param {*=} options
 * @returns {boolean}
 */
export function isAlpha(str, locale, options) {
  return validator.isAlpha(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} locale
 * @param {*=} options
 * @returns {boolean}
 */
export function isAlphanumeric(str, locale, options) {
  return validator.isAlphanumeric(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isNumeric(str, options) {
  return validator.isNumeric(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} countryCode
 * @returns {boolean}
 */
export function isPassportNumber(str, countryCode) {
  return validator.isPassportNumber(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isPort(str) {
  return validator.isPort(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isLowercase(str) {
  return validator.isLowercase(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isUppercase(str) {
  return validator.isUppercase(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isAscii(str) {
  return validator.isAscii(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isFullWidth(str) {
  return validator.isFullWidth(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isHalfWidth(str) {
  return validator.isHalfWidth(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isVariableWidth(str) {
  return validator.isVariableWidth(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isMultibyte(str) {
  return validator.isMultibyte(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isSemVer(str) {
  return validator.isSemVer(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isSurrogatePair(str) {
  return validator.isSurrogatePair(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isInt(str, options) {
  return validator.isInt(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isIMEI(str, options) {
  return validator.isIMEI(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isFloat(str, options) {
  return validator.isFloat(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isDecimal(str, options) {
  return validator.isDecimal(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isHexadecimal(str) {
  return validator.isHexadecimal(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isOctal(str) {
  return validator.isOctal(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} num
 * @returns {boolean}
 */
export function isDivisibleBy(str, num) {
  return validator.isDivisibleBy(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isHexColor(str, options) {
  return validator.isHexColor(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isRgbColor(str, options) {
  return validator.isRgbColor(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isHSL(str) {
  return validator.isHSL(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isISRC(str) {
  return validator.isISRC(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isMD5(str) {
  return validator.isMD5(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} algorithm
 * @returns {boolean}
 */
export function isHash(str, algorithm) {
  return validator.isHash(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isJWT(str) {
  return validator.isJWT(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isJSON(str, options) {
  return validator.isJSON(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isEmpty(str, options) {
  return validator.isEmpty(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @param {*=} max
 * @returns {boolean}
 */
export function isLength(str, options, max) {
  return validator.isLength(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isLocale(str) {
  return validator.isLocale(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @param {*=} max
 * @returns {boolean}
 */
export function isByteLength(str, options, max) {
  return validator.isByteLength(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isULID(str) {
  return validator.isULID(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} version
 * @returns {boolean}
 */
export function isUUID(str, version) {
  return validator.isUUID(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isMongoId(str) {
  return validator.isMongoId(...copied(arguments));
}

/**
 * @param {*} date
 * @param {*=} options
 * @returns {boolean}
 */
export function isAfter(date, options) {
  return validator.isAfter(...copied(arguments));
}

/**
 * @param {*} date
 * @param {*=} options
 * @returns {boolean}
 */
export function isBefore(date, options) {
  return validator.isBefore(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isIn(str, options) {
  return validator.isIn(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isLuhnNumber(str) {
  return validator.isLuhnNumber(...copied(arguments));
}

/**
 * @param {*} card
 * @param {*=} options
 * @returns {boolean}
 */
export function isCreditCard(card, options) {
  return validator.isCreditCard(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} locale
 * @returns {boolean}
 */
export function isIdentityCard(str, locale) {
  return validator.isIdentityCard(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isEAN(str) {
  return validator.isEAN(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isISIN(str) {
  return validator.isISIN(...copied(arguments));
}

/**
 * @param {*} isbn
 * @param {*=} options
 * @returns {boolean}
 */
export function isISBN(isbn, options) {
  return validator.isISBN(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isISSN(str, options) {
  return validator.isISSN(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} locale
 * @param {*=} options
 * @returns {boolean}
 */
export function isMobilePhone(str, locale, options) {
  return validator.isMobilePhone(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} locale
 * @returns {boolean}
 */
export function isPostalCode(str, locale) {
  return validator.isPostalCode(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isEthereumAddress(str) {
  return validator.isEthereumAddress(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isCurrency(str, options) {
  return validator.isCurrency(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isBtcAddress(str) {
  return validator.isBtcAddress(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isISO6346(str) {
  return validator.isISO6346(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isISO6391(str) {
  return validator.isISO6391(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isISO8601(str, options) {
  return validator.isISO8601(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isISO15924(str) {
  return validator.isISO15924(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isRFC3339(str) {
  return validator.isRFC3339(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isISO31661Alpha2(str, options) {
  return validator.isISO31661Alpha2(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isISO31661Alpha3(str, options) {
  return validator.isISO31661Alpha3(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isISO31661Numeric(str) {
  return validator.isISO31661Numeric(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isISO4217(str) {
  return validator.isISO4217(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isBase32(str, options) {
  return validator.isBase32(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isBase58(str) {
  return validator.isBase58(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isBase64(str, options) {
  return validator.isBase64(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isDataURI(str) {
  return validator.isDataURI(...copied(arguments));
}

/**
 * @param {*} url
 * @returns {boolean}
 */
export function isMagnetURI(url) {
  return validator.isMagnetURI(...copied(arguments));
}

/**
 * @param {*} url
 * @param {*=} options
 * @returns {boolean}
 */
export function isMailtoURI(url, options) {
  return validator.isMailtoURI(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isMimeType(str) {
  return validator.isMimeType(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isLatLong(str, options) {
  return validator.isLatLong(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} chars
 * @returns {string}
 */
export function ltrim(str, chars) {
  return validator.ltrim(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} chars
 * @returns {string}
 */
export function rtrim(str, chars) {
  return validator.rtrim(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} chars
 * @returns {string}
 */
export function trim(str, chars) {
  return validator.trim(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {string}
 */
export function escape(str) {
  return validator.escape(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {string}
 */
export function unescape(str) {
  return validator.unescape(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} keep_new_lines
 * @returns {string}
 */
export function stripLow(str, keep_new_lines) {
  return validator.stripLow(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} chars
 * @returns {string}
 */
export function whitelist(str, chars) {
  return validator.whitelist(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} chars
 * @returns {string}
 */
export function blacklist(str, chars) {
  return validator.blacklist(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} chars
 * @returns {boolean}
 */
export function isWhitelisted(str, chars) {
  return validator.isWhitelisted(...copied(arguments));
}

/**
 * @param {*} email
 * @param {*=} options
 * @returns {*}
 */
export function normalizeEmail(email, options) {
  return validator.normalizeEmail(...copied(arguments));
}

/**
 * @param {*} str
 * @returns {boolean}
 */
export function isSlug(str) {
  return validator.isSlug(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} options
 * @returns {boolean}
 */
export function isStrongPassword(str, options) {
  return validator.isStrongPassword(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} locale
 * @returns {boolean}
 */
export function isTaxID(str, locale) {
  return validator.isTaxID(...copied(arguments));
}

/**
 * @param {*} input
 * @param {*=} options
 * @returns {boolean}
 */
export function isDate(input, options) {
  return validator.isDate(...copied(arguments));
}

/**
 * @param {*} input
 * @param {*=} options
 * @returns {boolean}
 */
export function isTime(input, options) {
  return validator.isTime(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} locale
 * @returns {boolean}
 */
export function isLicensePlate(str, locale) {
  return validator.isLicensePlate(...copied(arguments));
}

/**
 * @param {*} str
 * @param {*=} countryCode
 * @returns {boolean}
 */
export function isVAT(str, countryCode) {
  return validator.isVAT(...copied(arguments));
}

/**
 * @param {string} name
 * @returns {string[]}
 */
export function locales(name) {
  const lists = { isAlphaLocales: validator.isAlphaLocales, isAlphanumericLocales: validator.isAlphanumericLocales, passportNumberLocales: validator.passportNumberLocales, isFloatLocales: validator.isFloatLocales, isMobilePhoneLocales: validator.isMobilePhoneLocales, isPostalCodeLocales: validator.isPostalCodeLocales, ibanLocales: validator.ibanLocales };
  if (!Object.prototype.hasOwnProperty.call(lists, name)) throw new TypeError(`unknown locale list ${name}`);
  return lists[name].slice();
}
