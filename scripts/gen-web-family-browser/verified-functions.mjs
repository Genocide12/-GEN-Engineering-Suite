import assert from 'node:assert/strict';

export async function verifyFunction({name, page, canvas, hasTouch}) {
  assert.equal(await page.title(), name);
  if (name === 'GenGrid') {
    // Public browser API from the shipped WASM control channel, not a test injection.
    await page.waitForFunction(() => typeof window.gengrid?.execute === 'function');
    const result = await page.evaluate(async () => {
      const execute = (command, params = {}) => window.gengrid.execute(command, params);
      await execute('file.new');
      await execute('cell.set', {cell:'A1', input:'7'});
      await execute('cell.set', {cell:'A2', input:'11'});
      await execute('cell.set', {cell:'B1', input:'=SUM(A1:A2)'});
      const before = await execute('cell.get', {cell:'B1'});
      await execute('cell.set', {cell:'A1', input:'31'});
      const after = await execute('cell.get', {cell:'B1'});
      return {before, after};
    });
    assert.equal(result.before.value, 18, 'initial formula must evaluate');
    assert.equal(result.after.value, 42, 'editing its input must recalculate the same formula');
    if (hasTouch) {
      // At the fixed phone viewport, tap the second visible cell in column A
      // and the end of the rendered formula field, then append 35 to 11.
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      await page.touchscreen.tap(53,240);
      await page.touchscreen.tap(270,179);
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      await page.keyboard.press('End');
      await page.keyboard.type('35');
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(resolve)));
      await page.keyboard.press('Enter');
      const read = () => page.evaluate(async () => {
        const get = cell => window.gengrid.execute('cell.get', {cell});
        return {input:(await get('A2')).value, formula:(await get('B1')).value};
      });
      const {setTimeout: delay} = await import('node:timers/promises');
      let edited;
      const deadline = performance.now() + 5000;
      do {
        edited = await read();
        if (edited.input === 1135 && edited.formula === 1166) break;
        await delay(80);
      } while (performance.now() < deadline);
      assert.deepEqual(edited,{input:1135,formula:1166},'touch-selected A2 edit must update the visible workbook');
      return {initial:result.before.value,recalculated:result.after.value,touchEdit:edited};
    }
    return {initial: result.before.value, recalculated: result.after.value};
  }
  assert.equal(name, 'GenAnything');
  // Locate the blue Open a file button in the rendered canvas, instead of assuming
  // a fixed Y position across different fonts, canvas sizes and viewports.
  const snapshot = (await canvas.screenshot({scale:'css'})).toString('base64');
  const button = await page.evaluate(async snapshot => {
    const image = new Image();
    image.src = 'data:image/png;base64,' + snapshot;
    await image.decode();
    const c = document.createElement('canvas');
    c.width=image.width;
    c.height=image.height;
    const context=c.getContext('2d');
    context.drawImage(image,0,0);
    const {data}=context.getImageData(0,0,c.width,c.height);
    let box;
    // The Rust theme's Open fill is RGB(22,89,196); accept small raster variations.
    for(let y=0;y<Math.min(c.height,500);y++) for(let x=0;x<c.width;x++){
      const i=(y*c.width+x)*4;
      if(Math.abs(data[i]-22)>4 || Math.abs(data[i+1]-89)>4 || Math.abs(data[i+2]-196)>4) continue;
      if(!box) box={left:x,right:x,top:y,bottom:y};
      box.left=Math.min(x,box.left); box.right=Math.max(x,box.right);
      box.top=Math.min(y,box.top); box.bottom=Math.max(y,box.bottom);
    }
    return box;
  },snapshot);
  assert.ok(button && button.right-button.left >= 100 && button.bottom-button.top >= 30,
    'expected a visible Open a file button in the actual rendering');
  const bounds = await canvas.boundingBox();
  assert.ok(bounds);
  const x = bounds.x + (button.left+button.right)/2;
  const y = bounds.y + (button.top+button.bottom)/2;
  const [chooser] = await Promise.all([
    page.waitForEvent('filechooser'),
    hasTouch ? page.touchscreen.tap(x,y) : page.mouse.click(x,y)
  ]);
  const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGOQ990CAAGvASEGKg0hAAAAAElFTkSuQmCC','base64');
  await chooser.setFiles({name:'gen-fixture.png',mimeType:'image/png',buffer:png});
  await page.waitForFunction(() => /gen-fixture\.png looks like an image/.test(
    document.querySelector('#genanything_status')?.textContent ?? ''));
  return {identifiedPng:true, openedVia:hasTouch?'tap':'mouse'};
}
