# Front page data

`reviews.json` – real reviews only. Each entry: `{"name":"…","place":"City, State","rating":5,"text":"…"}`.
The "What our users say" section and the average rating appear automatically once there is at least one entry.

`stats.json` – `{"biodatas_created": 1234}`. The "Biodatas created" figure is shown only when the number is 100 or more (rounded down to the nearest 100).

Edit these files, commit, and the site updates on the next deploy. Please only add reviews people actually gave you, with their permission.

`contact.json` – `{"email":"you@example.com","whatsapp":"919876543210"}`. When filled, the footer shows a Contact column and a floating WhatsApp button appears. Empty = hidden.

The website built into the admin server (`/admin` → Website / Site settings) has the same pieces: add a **Testimonials** module (with optional star rating), a **Counters** module for user counts, a **Split** module for a promo panel, and set the e-mail and WhatsApp number under Site settings → Contact. Hidden starter modules are included on the home page of a fresh database.

`stats.json` also accepts `"families": 5000` – the hero badge then reads “Trusted by 5,000+ families across India” (shown only at 100 or more; use a number you can stand behind).
