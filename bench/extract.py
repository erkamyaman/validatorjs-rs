import gzip, json, sys
cases, dest = sys.argv[1], sys.argv[2]
single = ['isEmail','isURL','isIP','isUUID','isCreditCard','isIBAN','isISO8601','isJSON','isStrongPassword',
          'isBase64','normalizeEmail','isDate','escape','isFQDN','isMACAddress','isHexColor','isNumeric']
locale = ['isMobilePhone','isAlpha','isPostalCode','isTaxID']
out = {f: [] for f in single + locale}
for line in gzip.open(cases, "rt", encoding="utf-8"):
    d = json.loads(line)
    f, a = d['fn'], d['args']
    if f not in out or 'ok' not in d or not a or not isinstance(a[0], str):
        continue
    if f in single and len(a) == 1:
        out[f].append([a, d['ok']])
    elif f in locale and len(a) == 2 and isinstance(a[1], str):
        out[f].append([a, d['ok']])
json.dump(out, open(dest, 'w', encoding='utf-8'), ensure_ascii=False)
