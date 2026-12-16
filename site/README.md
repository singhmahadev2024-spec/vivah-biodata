# Front page data

`reviews.json` – real reviews only. Each entry: `{"name":"…","place":"City, State","rating":5,"text":"…"}`.
The "What our users say" section and the average rating appear automatically once there is at least one entry.

`stats.json` – `{"biodatas_created": 1234}`. The "Biodatas created" figure is shown only when the number is 100 or more (rounded down to the nearest 100).

Edit these files, commit, and the site updates on the next deploy. Please only add reviews people actually gave you, with their permission.
