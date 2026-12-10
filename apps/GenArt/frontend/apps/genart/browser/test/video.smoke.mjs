import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";

const url = process.env.GENART_TEST_URL;
if (!url) throw new Error("GENART_TEST_URL must point to a served dist-browser/index.html");
const origin = new URL(url).origin;
const fixture = Buffer.from(await readFile(new URL("./red-blue.webm.b64", import.meta.url), "utf8"), "base64");
const browser = await chromium.launch({
  executablePath: process.env.CHROME_BIN || undefined, args: ["--no-sandbox"],
});
try {
  for (const mobile of [false, true]) {
    const page = await browser.newPage({
      viewport: mobile ? { width: 390, height: 844 } : { width: 1050, height: 800 },
      hasTouch: mobile, isMobile: mobile,
    });
    const unexpected = [];
    page.on("pageerror", error => unexpected.push(error.message));
    page.on("request", request => {
      if (/^https?:/.test(request.url()) && new URL(request.url()).origin !== origin) {
        unexpected.push(request.url());
      }
    });
    const activate = locator => mobile ? locator.tap() : locator.click();
    await page.goto(url);
    await activate(page.getByRole("button", { name: "Кадры из видео" }));
    await page.getByRole("heading", { name: "GenArt · Кадры из видео" }).waitFor();
    await page.locator('input[type="file"]').setInputFiles({
      name: "synthetic.webm", mimeType: "video/webm", buffer: fixture,
    });
    await page.getByRole("status").filter({ hasText: /Видео открыто/ }).waitFor();
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    const videoWidth = await page.locator("video").evaluate(node => node.getBoundingClientRect().width);
    assert.ok(videoWidth > 100 && videoWidth <= (mobile ? 390 : 1050));
    await page.getByRole("spinbutton", { name: "Кадров" }).fill("2");
    await page.getByRole("spinbutton", { name: "Интервал, мс" }).fill("1300");
    await activate(page.getByRole("button", { name: "Извлечь кадры" }));
    await page.getByRole("status").filter({ hasText: "Извлечено кадров: 2." }).waitFor();
    assert.ok(await page.locator("video").evaluate(node => node.currentTime < .05));
    assert.equal(await page.getByRole("img", { name: /Кадр/ }).count(), 2);

    for (const number of [1, 2]) {
      const transfer = page.waitForEvent("download");
      await activate(page.getByRole("link", { name: `Скачать кадр ${number} (PNG)` }));
      const download = await transfer;
      assert.equal(download.suggestedFilename(), `genart-frame-0${number}.png`);
      const bytes = await readFile(await download.path());
      assert.equal(bytes.subarray(1, 4).toString(), "PNG");
      const { width, height, rgba } = await page.evaluate(async data => {
        const image = new Image();
        image.src = "data:image/png;base64," + data;
        await image.decode();
        const canvas = document.createElement("canvas");
        canvas.width = image.naturalWidth;
        canvas.height = image.naturalHeight;
        const ctx = canvas.getContext("2d");
        ctx.drawImage(image, 0, 0);
        return {
          width: canvas.width, height: canvas.height,
          rgba: [...ctx.getImageData(32, 24, 1, 1).data],
        };
      }, bytes.toString("base64"));
      assert.deepEqual([width, height], [64, 48]);
      const [red, green, blue, alpha] = rgba;
      assert.equal(alpha, 255);
      if (number === 1) assert.ok(red > 220 && green < 30 && blue < 30, "first frame should be red");
      else assert.ok(blue > 220 && green < 30 && red < 30, `second frame should be blue; got ${rgba}`);
    }

    await page.locator('input[type="file"]').setInputFiles({
      name: "broken.webm", mimeType: "video/webm", buffer: Buffer.from("Not a video."),
    });
    await page.getByRole("status").filter({ hasText: /не смог открыть видео/ }).waitFor();
    assert.ok(await page.getByRole("button", { name: "Извлечь кадры" }).isDisabled());
    await activate(page.getByRole("button", { name: "Холст", exact: true }));
    await page.getByRole("heading", { name: "GenArt · Локальный холст" }).waitFor();
    assert.deepEqual(unexpected, []);
    console.log(`${mobile ? "touch 390px" : "desktop mouse"}: two distinct decoded WebM frames, actual PNG downloads, unsupported input and return to drawing`);
    await page.close();
  }
} finally {
  await browser.close();
}
