"""Optional offline Playwright check. Use with an installed Chromium binary."""
import json,sys
from pathlib import Path
from playwright.sync_api import sync_playwright

with sync_playwright() as pl:
    b=pl.chromium.launch(executable_path=sys.argv[1],args=['--no-sandbox'] if '--container' in sys.argv else [])
    page=b.new_page(offline=True)
    for f in sorted(Path('samples').glob('*.html')):
        expected=json.loads(f.with_suffix('.json').read_bytes())
        for width,zoom in [(1024,1),(520,1),(320,1),(1280,2),(768,2)]:
            page.set_viewport_size(dict(width=width,height=850))
            page.goto(f.resolve().as_uri())
            page.evaluate("z=>document.documentElement.style.zoom=z",zoom)
            assert page.evaluate('document.documentElement.scrollWidth <= innerWidth'),(f,width,zoom)
            assert page.locator('article').count()==len(expected['results'])
            assert page.locator('h1').inner_text().lower().replace(' ','-')==expected['decision']
            for row,article in zip(expected['results'],page.locator('article').all()):
                assert row['status'] in article.locator('strong').inner_text()
            links=page.locator('a').all()
            assert links
            for link in links:
                dest=link.get_attribute('href')
                assert dest.startswith('#rev-') and page.locator(dest).count()==1
                page.keyboard.press('Tab')
                assert link.evaluate('a=>a===document.activeElement')
            page.keyboard.press('Enter')
            page.wait_for_function('hash => location.hash === hash',arg=links[-1].get_attribute('href'), timeout=3000)
            print(f.stem,width,zoom,len(links),'OK',flush=True)
    print('Chromium',b.version)
    b.close()
