# Support website

`website/public/` contains the maintained support and privacy pages and shared assets.
`website/` also holds their browser tests.
Japanese uses `/`, English uses `/en/`, Simplified Chinese uses `/zh-Hans/`, and Traditional Chinese uses `/zh-Hant/`.
Each language has a home page, `/support/`, and `/privacy/`.

Run `mise x -- just check-website` from the repository root.
The command checks types, HTML, CSS, localization, the palette, and browser interactions.
The browser tests use a separate headless Chrome instance and cover navigation, keyboard access, text enlargement, contrast preferences, and failed asset requests.

Run `mise x -- just preview` from `website/` to serve the local preview at `http://127.0.0.1:4173/`.
Run the [website workflow](../.github/workflows/website.yml) from `main` to publish to `gymemo.yasunobu.dev`.
The workflow attests an archive of `public/`, `wrangler.jsonc`, and the dependency inventory.
The [shared publisher](https://github.com/34dipity/worker-sites/blob/main/docs/publish-static-sites.md) checks the attestation, source commit, and approval for `website-production` before requesting credentials through OpenID Connect.
Terraform manages the Custom Domain and the GitHub environment through the [site definition](https://github.com/34dipity/worker-sites/blob/main/catalog/gymemo.json).
The artifact contains the archive and its SHA-256 checksum.
After publication, `mise x -- just check-public-website` runs the same browser scenarios at the public HTTPS domain.
The [credential workflow](../.github/workflows/credentials.yml) checks authentication without publishing and verifies that an unprotected job can't fetch the website's credentials.
`mise x -- just setup-delivery WORKPLACE` plans the narrowly scoped Doppler identity setup.
Adding `--apply` creates the matching account and identity, refuses conflicting existing permissions, and verifies the GitHub environment variable.
The [hosting decision](adr/serve-support-pages-from-the-app-repository.md) separates website publication from app distribution.

## Domain checks

The `routes` entry in `website/wrangler.jsonc` bound `gymemo.yasunobu.dev` to `gymemo-support`.
Terraform imported the existing Custom Domain without changing the binding.
Wrangler [keeps the existing route](https://developers.cloudflare.com/workers/wrangler/configuration/#source-of-truth) when the configuration omits both route keys and sets `workers_dev` to false.

Before approving publication, run `mise x -- just plan worker-site-gymemo` in [worker-sites](https://github.com/34dipity/worker-sites/blob/main/docs/import-existing-settings.md).
Require an empty plan.
After publication, run the same plan and confirm the public browser checks pass.
If the plan reports a change, pause publication and compare the live binding with the catalog.
