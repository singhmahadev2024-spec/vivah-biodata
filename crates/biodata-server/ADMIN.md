# Admin panel and website

Open `/admin`. Sign in with a username and password. Leave the username empty to use the **owner** account
(the password you set in `ADMIN_PASSWORD`).

## Accounts and permissions
Owner → **Accounts** → *Add an account*. Roles:

| Role | Can do |
|---|---|
| admin | everything |
| publisher | view activity, edit earnings, edit **and publish** the website |
| editor | view activity, edit website **drafts** (cannot publish) |
| viewer | view only |
| custom | pick any of: view activity · edit (earnings) · delete data · view website · edit website · publish website · manage accounts |

People can only give out permissions they have themselves. Changing someone's rights or password signs them out.
**Audit log** lists who signed in, deleted, published or changed what.

## The website
`/` and `/<page>` serve the public marketing site. **Website** tab: create pages, add *modules*
(hero, stats, features, steps, gallery, testimonials, pricing, FAQ, download, text, call-to-action, contact, video),
reorder, hide, copy, upload pictures, set menu position and search description, **Preview** before publishing, and
restore any of the last 25 versions. **Site settings**: name, logo, colours, font, links used by the download buttons,
announcement bar, footer, SEO. The first start publishes Home, Download, Contact and Privacy pages so the site is live at once.
Only add testimonials from real users.

## Routes
**Routes** tab lists every address (public pages and all API routes) with the permission each needs.

## Environment
`ADMIN_PASSWORD` (≥10 chars, required), `PORT`, `DATABASE_PATH`, `RETENTION_DAYS` (activity data only; pages, accounts and
earnings are kept), `COOKIE_SECURE`, `MAX_EVENTS`. Set `site_url` in Site settings to your public address for correct canonical links and sitemap.

## Animations and more modules

New modules: split (text + picture), counters, logos, comparison, timeline, team, notice, spacer. Animations use AOS (bundled at `/assets/`, no external requests): choose a site default under Site settings → Animations and override it per module ("Scroll animation"). Pages show everything without JavaScript or with reduced motion.

## Design (Site settings → Brand)

**Design** switches between *Blush* (centred hero with flowers, pink glow, bold headings) and *Classic* (split hero). **Soft section background** and **Hero glow colour** set the tints; **Main colour** and **Accent colour** recolour buttons, headings and the header. On the Hero module, tick **Centred layout** to use the flower hero. Everything on every page – text, order, visibility, animation – is edited under **Website**.

## Two ways to run the website from the panel

**A. Deploy the server (everything live and editable).** In Render choose *New → Blueprint* and pick this repository (`render.yaml` is included).
Enter your own `ADMIN_PASSWORD` when asked. After the first start open `/admin`, then in *Site settings* set **Public address** (`site_url`).
The same image runs anywhere Docker runs: `docker build -f Dockerfile.server -t vivah-admin .`

**B. Export to GitHub Pages (stay static).** Edit a page under *Website*, press **Export for GitHub Pages**, and save the downloaded file as
`site/index.html` in the repository (the animation files are copied automatically by the workflow). Commit it and the Pages site updates on the next deploy.
Exported pages are a snapshot: links between pages and the live reviews files are not included.
