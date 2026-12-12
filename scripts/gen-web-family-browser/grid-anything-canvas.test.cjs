// Run with: node --test canvas-pixels.test.cjs
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

for (const name of ["GenGrid", "GenAnything"]) {
  const lower = name.toLowerCase();
  const id = lower + "_canvas";
  const script = fs.readFileSync(path.join(__dirname, "../../apps", name, "apps", lower + "-web", "canvas-pixels.js"), "utf8");

class Observer {
  constructor(callback) { this.callback = callback; }
  notify(entries) { this.callback(entries, this); }
}
class Measure {
  constructor(width, height) { this.inlineSize = width; this.blockSize = height; }
}
class Entry {
  constructor(id, pixelWidth, pixelHeight) {
    this.target = {id};
    this.contentBoxSize = [new Measure(393, 659)];
    this.devicePixelContentBoxSize = [new Measure(pixelWidth, pixelHeight)];
  }
}

function handle(dpr, entries) {
  const window = {devicePixelRatio: dpr, ResizeObserver: Observer};
  vm.runInNewContext(script, {window});
  let observed;
  const observer = new window.ResizeObserver((records, self) => {
    assert.equal(self, observer);
    observed = records;
  });
  observer.notify(entries);
  return observed;
}

test(name + ": corrects a misreported device box while retaining native entry and size prototypes", () => {
  const input = new Entry(id, 393, 659);
  const [fixed] = handle(3, [input]);
  assert.ok(fixed instanceof Entry);
  assert.ok(fixed.devicePixelContentBoxSize[0] instanceof Measure);
  assert.deepEqual([fixed.devicePixelContentBoxSize[0].inlineSize, fixed.devicePixelContentBoxSize[0].blockSize], [1179, 1977]);
  assert.equal(fixed.contentBoxSize[0].inlineSize, 393);
  assert.equal(input.devicePixelContentBoxSize[0].inlineSize, 393);
});

test(name + ": passes correct DPR 1 and DPR 3 sizes, zero box, missing physical box, and unrelated targets through", () => {
  const normal = new Entry(id, 393, 659);
  const physical = new Entry(id, 1179, 1977);
  const unrelated = new Entry("controls", 393, 659);
  const noBox = new Entry(id, 393, 659);
  delete noBox.devicePixelContentBoxSize;
  const zero = new Entry(id, 0, 0);
  zero.contentBoxSize = [new Measure(0, 0)];
  assert.equal(handle(1, [normal])[0], normal);
  for (const entry of [physical, unrelated, noBox, zero]) {
    assert.equal(handle(3, [entry])[0], entry);
  }
  assert.doesNotThrow(() => vm.runInNewContext(script, {window: {}}));
});

}
