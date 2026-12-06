const validator = require(process.argv[2]);
const inputs = require(process.argv[3]);
const MIN_CALLS = 200000, ROUNDS = 9;
const out = {};
for (const [fn, cases] of Object.entries(inputs)) {
  const f = validator[fn];
  for (const [args, want] of cases) {
    const got = f(...args);
    if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${fn}(${JSON.stringify(args)}) = ${got}, recorded ${want}`);
  }
  const reps = Math.ceil(MIN_CALLS / cases.length);
  const calls = reps * cases.length;
  let sink = 0;
  const run = () => {
    const t = process.hrtime.bigint();
    for (let r = 0; r < reps; r++) for (let i = 0; i < cases.length; i++) {
      const a = cases[i][0];
      const v = a.length === 1 ? f(a[0]) : f(a[0], a[1]);
      sink += v === true ? 1 : typeof v === 'string' ? v.length : 0;
    }
    return Number(process.hrtime.bigint() - t) / calls;
  };
  run(); run();
  const ts = [];
  for (let k = 0; k < ROUNDS; k++) ts.push(run());
  ts.sort((x, y) => x - y);
  out[fn] = { ns: ts[ROUNDS >> 1], inputs: cases.length, sink };
}
console.log(JSON.stringify(out));
