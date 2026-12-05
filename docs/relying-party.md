# Implementing a hoom relying party

This is what a site has to do to accept hoom logins, on top of its normal OIDC
login. The protocol itself is in [protocol.md](protocol.md), the wire format in
`source/generated/schema/`, and [the Forgejo guide](guides/forgejo/readme.md)
works through adding it to an existing app.

In short, an RP needs:

- the `hoom-login` tag on its sign-in pages;
- the start endpoint;
- a separate redirect URI per provider.

Its normal OIDC callback stays as it is.

Hosted identity brokers (Auth0, Clerk, Cognito, Okta and the like) are the relying
party toward Google and the rest, so only those vendors can add hoom to their hosted
login pages. Self-hosted brokers (Keycloak, Authentik and similar) can be extended
the same way as any other app.

## Endpoints and markup

### Login tag

Every page where the user can sign in puts a `<meta name="hoom-login">` tag as a direct child of `<head>`:

```html
<meta name="hoom-login" content='{"providers":["https://idp.example"],"open":true,"start":"/auth/hoom/start"}'>
```

The `content` attribute is single-quoted JSON, HTML-escaped (`&` → `&amp;`, `'` → `&#39;`, `<` → `&lt;`). List every provider the RP has a static registration with in `providers`. Set `open` only if the RP supports [dynamic providers](#dynamic-providers-open).

### Start endpoint: `POST <start>`

- Accept only `Content-Type: application/json` and answer anything else with 415. A cross-site page can't send JSON without a CORS preflight, so this endpoint needs no CSRF token. Exempt it from the framework's CSRF middleware, and say why in a comment.
- Body: `StartRequest` (`{"provider": "...", "discovery": "..."?}`).
- Normalize `provider` to a bare origin. Reject it with 400 unless it is a static provider or the RP is open.
- Find the client (static, cached dynamic, or register a new one; see below).
- Generate `state`, `nonce` and a PKCE S256 `code_verifier`. Store them in the session together with the provider's key and expected issuer, replacing any login already in progress.
- Respond 200 with `StartResponse` (`{"authorization_url": "..."}`). The URL must start with the provider's discovery `authorization_endpoint` and carry `response_type=code`, `client_id`, `redirect_uri`, `scope` (at least `openid`), `state`, `nonce`, `code_challenge` and `code_challenge_method=S256`. Don't add `login_hint`: the extension sets it.
- On failure, respond with a `StartError` (`{"error": "human readable"}`):
  - 400 for bad requests, including a dynamic provider whose URL the guard refuses outright (scheme, IP literal);
  - 415 for the wrong content type;
  - 502 when the provider fails (unreachable, resolves to a refused address, bad discovery, failed registration).
- Pending logins should expire (10 minutes is reasonable).

### Callback: `GET <callback prefix>/<key>`

Each provider gets its own redirect URI, distinguished by `key`. A static provider's key is configured. A dynamic provider's key is random and assigned at registration.

1. Remove the pending login from the session first, whatever the outcome, so a callback can't be replayed and a stray one cancels the login in progress. If `error` is present, show it. Don't sign in.
2. Require `state` to equal the pending state, and `key` to equal the key of the provider the login started with. Otherwise respond 400 (this is the mix-up defense).
3. If `iss` (RFC 9207) is present, it must equal the expected issuer. Otherwise respond 400.
4. Exchange the code with the stored `code_verifier`, and validate the ID token with your OIDC library: signature via the provider's JWKS, `iss`, `aud`, `exp`, `nonce`.
5. Hand the application `{issuer, subject, claims}`. The application must identify the user by `(issuer, subject)`, never by email or other claims: with open federation anyone can run a provider that asserts any email.

## Static providers

These are configured ahead of time with `origin`, `client_id`, `client_secret`, `key`, optional `discovery` (default `<origin>/.well-known/openid-configuration`) and optional extra `scopes`. They use the normal HTTP client, with no address restrictions. The Discovery 4.3 issuer check below is required for dynamic providers. For static providers it can be skipped, which is needed for Microsoft's templated multi-tenant issuer.

## Dynamic providers (open)

The first time a start request names a provider that isn't static:

1. Discovery URL: `StartRequest.discovery` if present (it must be on the provider origin, else 400), otherwise the default.
2. Fetch it and check that `issuer` + `/.well-known/openid-configuration` equals the discovery URL (trailing `/` on the issuer stripped), as OIDC Discovery 4.3 requires.
3. If there is no `registration_endpoint`, respond 502 with `StartError` "`<origin>` doesn't let sites register automatically".
4. Generate a key and register (RFC 7591 / OIDC Registration) with `redirect_uris: [<callback prefix>/<key>]`, `client_name`, `client_uri` (the RP's base URL), `response_types: ["code"]`, `grant_types: ["authorization_code"]` and `token_endpoint_auth_method: "client_secret_basic"`. Use whatever auth method the response says.
5. Store `{origin, key, issuer, client_id, client_secret, registration response}` in the registration store. This store must be persistent in production. If two starts race, keep the first stored record, and use the stored record for the request that lost.

Every outbound request to a dynamic provider (discovery, registration, JWKS, token, userinfo) goes through the guarded HTTP client:

- `https` only.
- Resolve the host and refuse to connect if any address is loopback, private (RFC 1918, fc00::/7), link-local, CGNAT (100.64/10), multicast, unspecified, broadcast or documentation-range. The check must apply to the address actually connected to (custom resolver/connector), not a separate lookup, so DNS rebinding doesn't bypass it.
- 10 s timeout, 1 MiB response limit, no redirects.
- For development only, it may additionally allow `http` and loopback addresses for the host names `localhost`, `127.0.0.1` and `[::1]`. This must be off by default.

Rate limit registrations, and apply allow/deny lists if needed: identities cost nothing to create, just as with OpenID 1.
