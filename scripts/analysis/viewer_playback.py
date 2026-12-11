"""Run against the existing repository server with Playwright and Chromium.

python scripts/analysis/viewer_playback.py http://127.0.0.1:3000 --timing
"""
import argparse
import json
import shutil

from playwright.sync_api import expect, sync_playwright


def check(page, url, timing):
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    def record_console(msg):
        if msg.type == "error":
            errors.append(f"{msg.location.get('url')}: {msg.text}")

    page.on("console", record_console)
    page.set_default_timeout(60_000)
    root = url.rstrip("/")
    web = root if root.endswith("/web") else root + "/web"
    page.goto(web + "/?s=hoplite_vs_sparabara")
    ready = """() => window.__bsim?.frame?.t === 0 && __bsim.meta.els.length === 2
        && __bsim.frame.R.length && __bsim.frame.summary?.clock"""
    page.wait_for_function(ready)
    expect(page.locator("#stage canvas")).to_be_visible()
    worker = next((w for w in page.workers if w.url.endswith("/sim-worker.js")), None)
    assert worker, "The simulation module worker did not start"
    assert not page.evaluate("!!__bsim.wasm().memory"), "Fell back to the synchronous engine"
    start_clock = page.locator("#clock").inner_text()

    # Zooming while paused requests figure data without advancing the battle.
    page.evaluate("async () => { const b = __bsim; await b.view(b.frame.R[0], b.frame.R[1], 1.5); }")
    page.wait_for_function("""() => __bsim.frame.D?.length > 0 &&
        __bsim.frame.D.length === 6 * __bsim.frame.E?.length""")
    assert page.evaluate("__bsim.frame.t") == 0
    page.locator("#fit").click()
    page.wait_for_function("__bsim.cam.s < 0.6")

    for speed in (60, 100):
        button = page.locator(f'[data-speed="{speed}"]')
        button.click()
        expect(button).to_have_class("on")
        start = page.evaluate("__bsim.frame.t")
        page.locator("#play").click()
        page.wait_for_function("t => __bsim.frame.t > t", arg=start)
        if timing:
            report = page.evaluate("""async () => {
              const frames = [], start = performance.now(), t = __bsim.frame.t;
              let last = start;
              await new Promise(done => requestAnimationFrame(function sample() {
                const now = performance.now();
                frames.push(now - last); last = now;
                if (now - start < 2000) requestAnimationFrame(sample); else done();
              }));
              const seconds = (last - start) / 1000;
              frames.sort((a,b) => a-b);
              const median = (frames[(frames.length - 1) >> 1] + frames[frames.length >> 1]) / 2;
              return {fps: +(frames.length/seconds).toFixed(1),
                rate: +((__bsim.frame.t-t)/seconds).toFixed(1),
                median_ms: +median.toFixed(1)};
            }""")
            print(json.dumps({"speed": speed, **report}), flush=True)
        # A tick can already be in flight when the user pauses.
        paused = page.evaluate("async () => { await __bsim.pause(); return __bsim.frame.t; }")
        expect(page.locator("#play")).to_contain_text("Play")
        page.evaluate("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))")
        assert page.evaluate("__bsim.frame.t") == paused

    before_skip = page.locator("#clock").inner_text()
    page.locator("#skip10").click()
    page.wait_for_function("""t => __bsim.frame.t === t + 600 &&
        __bsim.frame.summary?.clock === document.querySelector('#clock').textContent""", arg=paused)
    assert page.locator("#clock").inner_text() != before_skip
    page.locator("#gear").click()
    with page.expect_event("worker") as replacement:
        page.locator("#reload").click()
    page.wait_for_function(ready)
    assert replacement.value in page.workers and worker not in page.workers
    expect(page.locator("#clock")).to_have_text(start_clock)
    expect(page.locator("#err")).to_be_hidden()
    assert not errors, errors
    print("Worker playback, paused zoom, 60× and 100×, skip and restart passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url", help="Repository server root or /web/ URL")
    parser.add_argument("--timing", action="store_true", help="Report two seconds per speed without a pass threshold")
    args = parser.parse_args()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=shutil.which("chromium"))
        try:
            check(browser.new_page(viewport={"width": 1100, "height": 720}), args.url, args.timing)
        finally:
            browser.close()
