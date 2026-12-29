# Helmwing brand kit 1.0

Unzip the entire archive and open index.html in a modern browser. Everything works locally. No account, server or build step is required.

## File map

- Helmwing-Brand-Guide.pdf is the 12-page reference for positioning, logo use, colors, type, interface design, copy and applications. Guide.html is the editable source. Print it with CSS page size, background graphics and no browser headers. Overview.html is the source for the overview.
- 01-Logo contains the original G2.3B master, compact and micro artwork, outlined wordmarks, favicon material, raster exports and web integration instructions. The physical pin example is under 05-Applications.
- 02-System contains the component demo, standalone SVG icons, custom graphics, fonts, OFL licenses, tokens.json, tokens.css and base.css. Include tokens.css before base.css. The default is dark. Apply data-theme="light" to the body for the light theme. The .ico class supplies the default icon size. Standalone SVG icons inherit currentColor when inlined.
- 03-Product contains two linked offline mockups and screenshot exports. Open Website.html and choose Explore the demo. Select a row, filter checks, toggle the dependency map and switch themes. Dashboard.html#review opens a proposed fix. The product, commands and sample results are illustrative. No repository access, approvals, writes, telemetry or live services are involved.
- 04-Marketing contains the letter-size PDF and six PNG layouts with matching editable HTML. Messaging.md includes a description, launch posts, email, README copy and demo script. Verify feature availability before publication.
- 05-Applications contains illustrative generated mockups. Use the SVG originals for manufacturing and signage.

## Editing

Keep the relative folder structure. Edit the HTML, CSS and SVG files in a text editor. When changing a token, update both JSON and CSS, then recheck contrast. The contrast CSV checks individual foreground/background combinations only. It is not an accessibility audit. Use the supplied logo artwork as the source of truth.

To export campaign artwork after editing, open the matching HTML in a desktop browser at 100% zoom. Capture the fixed-size body at 1× with the dimensions below. For the one-sheet print to Letter with no margins, no browser headers and background graphics enabled.

| File | Size in pixels |
| --- | --- |
| Social-Preview | 1200 × 630 |
| Social-Square | 1080 × 1080 |
| Profile-Banner | 1584 × 396 |
| GitHub-Banner | 1280 × 400 |
| Presentation-Cover | 1920 × 1080 |
| LinkedIn-Post | 1200 × 627 |

Desktop examples use a 1440 px viewport. Mobile examples use 390 px. The name, address and proposed content are design assets only. Nothing has been deployed or published.
