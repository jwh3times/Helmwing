# Helmwing • Angular Merge
G2.3B | Final logo files

Start with web/responsive-symbol.svg for the wing alone or web/responsive-dark.svg for the full logo on graphite. Use responsive-light.svg for light backgrounds. The wordmark is outlined Space Grotesk Bold. No font installation is required.

## Choosing the artwork
Use the displayed width in CSS pixels, independent of screen density.

| Symbol or tile | Full horizontal logo | Drawing |
| --- | --- | --- |
| 64 px and up | 297 px and up | Master, two paths converging into one commit |
| 32–63 px | 149–296 px | Compact, wider channels |
| 16–31 px | 112–148 px | Micro, one simplified path |

Below 112 px of horizontal space, use the wing alone. Leave at least one quarter of the wing width clear on every side. Keep the aspect ratio. Use the single-color white or black SVG for single-ink output. For a physical pin use a backing plate to hold the separate center feather. Confirm minimum gaps with the fabricator. The pin image illustrates placement only.

## Web
Serve the contents of web/ under /brand/. The responsive files switch artwork when loaded as external images. Use the static SVGs in svg/ for inline markup, design tools, PDF and print. For raster exports choose the artwork by display size first, then export at the required density. PNG filenames describe physical pixels at 1×.

```html
<link rel="icon" href="/brand/favicon.ico" sizes="16x16 32x32 48x48">
<link rel="icon" href="/brand/favicon.svg" type="image/svg+xml" sizes="any">
<link rel="apple-touch-icon" href="/brand/apple-touch-icon.png">
<link rel="manifest" href="/brand/site.webmanifest">
<img src="/brand/responsive-dark.svg" width="232" height="50" alt="Helmwing">
```

The SVG favicon uses the micro drawing for reliable tab rendering. The ICO includes three sizes. The maskable icon reserves padding for launcher crops. Merge the icon definitions into an existing manifest if applicable.

Signal orange #FF692F • Graphite #10151D • White #FFFFFF
