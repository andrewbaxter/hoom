# Protocol

Three parties: the identity provider (IdP), the relying party (RP), and the extension.

## Identity provider: `<meta name="hoom-identity">`

On any page where the user is logged in, the IdP puts a tag in `<head>` whose `content` is JSON (`source/generated/schema/identity_meta.json`):

```html
<meta name="hoom-identity" content='{"account":"alice","name":"Alice","icon":"/icon.svg"}'>
```

- `account` (required): stable opaque id for the account, or for the identity if the provider offers several per account. Sent back to the RP, which should pass it as `login_hint`.
- `name` (optional): display name.
- `icon` (optional): icon URL, absolute or relative to the page. Falls back to `<link rel="icon">`, then `/favicon.ico`.

The provider id is **not** in the tag. It is the origin of the page the tag appears on, as seen by the browser's URL bar. That is what makes registration safe: a page can only register accounts for its own origin, and the stored icon is fetched by the extension, not supplied as data.

When the extension sees this tag the toolbar button shows an `ID` badge. Clicking it offers to add (or update) the account. Registered accounts are keyed by `(origin, account)`, so several accounts at one provider are separate entries. The `name` and `icon` come from the page, so a lookalike site can call itself anything; the popup always shows the origin next to them, and that is the part to check.

## Relying party: `<meta name="hoom-login">`

A page that accepts hoom login puts a tag in `<head>` (`source/generated/schema/login_meta.json`):

```html
<meta name="hoom-login" content='{"providers":["https://accounts.example.com"],"start":"/auth/hoom/start"}'>
```

- `providers`: origins of accepted IdPs. Each must be a bare origin (`https://host[:port]`, no path). The RP must be registered as an OIDC client with each. Non-`https` origins are ignored, except `http://localhost` for development.
- `open` (optional, default `false`): also accept providers not in `providers`. See [Open federation](#open-federation).
- `start`: the start endpoint, absolute or relative to the page. Must be on the page's origin.

The toolbar button shows an `IN` badge. Clicking it lists the user's registered accounts whose provider is in `providers`, ordered: accounts already used on this site (most recent first), then other registered accounts (dimmed; most recently used anywhere first), then, for accepted providers where the user has no account, an entry that opens the provider so they can register (derived from the origin, not supplied by the page). The extension keeps the last-use time per account and per site in local extension storage for this ordering; nothing is sent anywhere.

## Start endpoint

When the user picks an account, the extension POSTs JSON to `start` **from the page's context**, with the page's cookies, so the RP can bind the attempt to the existing session (`source/generated/schema/start_request.json`):

```json
{"provider":"https://accounts.example.com"}
```

The account is deliberately not included: the RP shouldn't learn who the user is until the provider says so. If the provider's `hoom-identity` tag named a non-default `discovery` document, it's included as `discovery` (it describes the provider, not the account). The RP generates `state`, `nonce` (and PKCE if it uses it), stores them in the session, and responds (`source/generated/schema/start_response.json`):

```json
{"authorization_url":"https://accounts.example.com/authorize?response_type=code&client_id=...&redirect_uri=...&state=...&nonce=..."}
```

After verifying the URL (next section) the extension sets `login_hint` in its query to the chosen account, replacing any value the RP put there, and navigates.

On failure the RP may respond with a non-2xx status and `{"error":"..."}` (`source/generated/schema/start_error.json`). The popup shows the message, attributed to the site. Other error bodies are shown raw.

## The check

Before navigating, the extension fetches `https://<provider>/.well-known/openid-configuration` from the provider's origin and reads `authorization_endpoint`, which must itself be on the provider's origin. It navigates to `authorization_url` only if its origin and path exactly equal the endpoint's (query string ignored). Otherwise it shows an error and does nothing. See `hoom_protocol::verify::check_authorization_url`.

That is the whole security argument: the RP builds the request, the provider's own discovery document decides where requests may go, and the extension holds the two to each other. The RP cannot send the user to a lookalike domain, a sibling path, or a downgrade to `http`. The rest of the flow (redirect back to `redirect_uri`, code exchange) is standard OIDC, and the IdP's registered redirect URIs protect it as usual.

What this does *not* do: it can't stop a consent screen from asking for too much, and it can't help if the IdP itself is compromised. It also requires the RP to be a client of each provider, like any OIDC RP: registered ahead of time, or on first use for an open RP. And it only helps a user who has learned to sign in through hoom: a phishing site can still draw its own button and hope the user uses it.

## Open federation

OpenID 1/2 let any site accept any provider, including one the user ran themselves. OIDC normally doesn't, because the RP needs a client registration (`client_id`, registered `redirect_uri`) at every provider. An RP that sets `"open": true` gets that back by registering on first use:

```html
<meta name="hoom-login" content='{"providers":["https://accounts.example.com"],"open":true,"start":"/auth/hoom/start"}'>
```

The popup then offers every registered account, not just ones at listed providers. The exception is accounts at providers in the known-provider table (Google, Apple, Microsoft, GitHub), which are offered only if listed, because those providers don't allow open registration (`hoom_protocol::verify::provider_accepted`). `providers` still controls the "register an account at X" suggestions, and may be empty.

Nothing changes on the extension's side of the check: it compares the RP's authorization URL against the provider's own discovery document, and that doesn't depend on whether the RP knew the provider in advance. hoom also takes care of the two things that made OpenID 1 awkward to use. The user never types an identifier URL, because they register the account from their provider's page. And sites never draw provider buttons. A self-hosted provider only has to put the `hoom-identity` tag on its pages and support Dynamic Client Registration.

What an open RP has to do for a provider it hasn't seen before (discovery, registration, per-provider redirect URIs, outbound request restrictions, identifying users by `(iss, sub)`) is in [relying-party.md](relying-party.md#dynamic-providers-open).

Providers need to allow anonymous registration and should present such clients honestly.

Open registration isn't the only way to remove pre-registration. [Client ID Metadata Documents](https://datatracker.ietf.org/doc/draft-ietf-oauth-client-id-metadata-document/) make the `client_id` a URL serving the client's metadata, so no registration state is kept anywhere. That would fit the same `open` flag with no protocol change, since it's entirely between the RP and the provider, but provider support is newer.

## Providers that don't publish the tag yet

`source/protocol/known_providers.json` (`hoom_protocol::known`, copied into the extension by the build) is a table of existing providers (Google, Apple, Microsoft, GitHub), read by the popup (`known.rs`) and the background script (for the badge). On one of those origins the badge shows a grey `ID` and the popup offers registration with the account typed by hand (prefilled from GitHub's `<meta name="user-login">` where available); the origin still comes from the URL bar, and the account is only a login hint. Because several of these providers don't have a page you can stay on while signed in (accounts.google.com and appleid.apple.com redirect elsewhere), the options page also offers "Register by hand" with the provider picked from the table, which is equally safe since the origin comes from the table either way.

Each entry records where the provider publishes its authorization endpoint: discovery URLs when they aren't at the default path (Microsoft publishes `common`, `consumers` and `organizations` documents; RPs using a specific tenant's endpoint won't match), or the endpoint itself for providers with no discovery document (GitHub). All must be on the provider's origin, so this doesn't weaken the check. The table is consulted at login time, not copied into the store, so updating it applies to existing accounts. The same is available to providers that adopt the tag via the optional `discovery` field of `IdentityMeta`. A page's own tag always wins over the table.

Relying parties still need the `hoom-login` tag and start endpoint, and must be registered as a client with the provider as usual.

## Is there a schema for the meta element itself?

No. JSON Schema describes JSON, and there is no equivalent standard for validating an HTML element's attributes (the HTML spec only has a loosely-maintained registry of `meta` names). So the contract is stated in prose: a `<meta>` that is a direct child of `<head>`, with `name` as above and `content` holding JSON valid against the corresponding schema in `source/generated/schema/`. The content script only looks at direct children of `<head>`, so markup injected into the body can't impersonate the tags.
