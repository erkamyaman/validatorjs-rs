import re, sys, pathlib
root = pathlib.Path(sys.argv[1])
idx = (root/"src/index.js").read_text()
body = re.search(r"const validator = \{(.*?)\n\};", idx, re.S).group(1)
names = [n.strip() for n in body.replace("\n", "").split(",") if n.strip()]
skip = {"version", "toString", "isAlphaLocales", "isAlphanumericLocales", "passportNumberLocales",
        "isFloatLocales", "isMobilePhoneLocales", "isPostalCodeLocales", "ibanLocales", "isFreightContainerID"}
strings = {"ltrim","rtrim","trim","escape","unescape","stripLow","whitelist","blacklist"}
numbers = {"toFloat","toInt"}
sigs = {}
for f in (root/"src/lib").glob("*.js"):
    for m in re.finditer(r"export (?:default )?function (\w+)\(([^)]*)\)", f.read_text()):
        sigs[m.group(1)] = [p.split("=")[0].strip() for p in m.group(2).split(",") if p.strip()]
out = ["// Verification surface for rust-anything: one wrapper per validator.js function, forwarding",
       "// every argument. Object arguments after the first are copied first, because validator.js",
       "// writes its defaults into the options object it is given and the Rust crate takes options",
       "// by reference. toDate returns epoch milliseconds (or null) instead of a Date.",
       "import validator from '../index';", "",
       "function copied(args) {",
       "  return Array.prototype.map.call(args, (a, i) => {",
       "    if (i === 0 || a === null || typeof a !== 'object') return a;",
       "    try { return structuredClone(a); } catch (e) { return a; }",
       "  });",
       "}", ""]
for n in names:
    if n in skip: continue
    ps = sigs[n] + (["max"] if n in ("isByteLength", "isLength") else [])
    ret = "{string}" if n in strings else "{number}" if n in numbers else "{?number}" if n == "toDate" else "{*}" if n == "normalizeEmail" else "{boolean}"
    doc = ["/**"] + [f" * @param {{{'*' if i == 0 else '*='}}} {p.lstrip('_')}" for i, p in enumerate(ps)] + [f" * @returns {ret}", " */"]
    args = ", ".join(p.lstrip('_') for p in ps)
    if n == "toDate":
        call = f"const d = validator.toDate(...copied(arguments));\n  return d === null ? null : d.getTime();"
    else:
        call = f"return validator.{n}(...copied(arguments));"
    out += doc + [f"export function {n}({args}) {{", f"  {call}", "}", ""]
out += ["/**", " * @param {string} name", " * @returns {string[]}", " */",
        "export function locales(name) {",
        "  const lists = { isAlphaLocales: validator.isAlphaLocales, isAlphanumericLocales: validator.isAlphanumericLocales, passportNumberLocales: validator.passportNumberLocales, isFloatLocales: validator.isFloatLocales, isMobilePhoneLocales: validator.isMobilePhoneLocales, isPostalCodeLocales: validator.isPostalCodeLocales, ibanLocales: validator.ibanLocales };",
        "  if (!Object.prototype.hasOwnProperty.call(lists, name)) throw new TypeError(`unknown locale list ${name}`);",
        "  return lists[name].slice();", "}", ""]
(root/"src/verify").mkdir(exist_ok=True)
(root/"src/verify/adapter.js").write_text("\n".join(out))
print(len([n for n in names if n not in skip]), "wrappers")
