# Adding hoom to a relying party: Forgejo as a worked example

This guide is for a developer who runs or maintains a site with "Sign in with…" buttons and wants to accept hoom logins. It explains what a relying party (RP) has to provide, then works through a real codebase: [Forgejo](https://forgejo.org), the self-hosted Git forge (written in Go), at release **v17.0.1**. The changes are next to this guide: [a patch](0001-feat-hoom-sign-in-start-endpoint.patch) against that release and [a custom template](header.tmpl).

## What hoom is, from the RP's side

hoom is a browser extension. The user registers their accounts with it from each identity provider's own pages. Instead of drawing a button per provider, a site lists the providers it accepts, and the extension shows the user's matching accounts in browser UI. When the user picks one, the extension asks the site to start an ordinary OIDC (or OAuth2) login and navigates to the provider. Before navigating, it checks that the URL the site returned really is that provider's authorization endpoint, as published in the provider's own discovery document. The protocol is in [protocol.md](../../protocol.md), and the full RP contract is in [relying-party.md](../../relying-party.md).

An RP needs three things, and one of them it already has:

1. **A tag on the sign-in page**, a direct child of `<head>`:
   ```html
   <meta name="hoom-login" content='{"providers":["https://idp.example"],"start":"/user/hoom/start"}'>
   ```
   `providers` lists the origins of the providers you have a client registration with. `start` is your start endpoint.
2. **A start endpoint.** The extension POSTs `{"provider":"https://idp.example"}` as JSON, from the page (so with the page's cookies). You begin the login exactly as your provider button would: generate `state`, PKCE (and a nonce if your library uses one), store them in the session, build the authorization URL. But instead of redirecting, you respond with `{"authorization_url":"..."}`. On failure, send a 4xx/5xx with `{"error":"..."}`. Don't add `login_hint`: the extension adds it, so you only learn who the user is from the provider.
3. **A callback.** Keep the one you have. The provider redirects back to your registered `redirect_uri` as usual.

In most OAuth libraries, the start endpoint is the existing "redirect to provider" handler with the final `302` swapped for a JSON body. Most of the work is finding that seam in your codebase.

## How Forgejo signs in with OAuth2 today

All references are to the unpatched v17.0.1 tree.

- **Authentication sources.** An admin adds an OAuth2 source (admin UI or `forgejo admin auth add-oauth`): a provider type (`openidConnect`, `github`, `gitlab`, …), client id/secret, and for OpenID Connect a discovery URL. Each source is registered with the [goth](https://github.com/markbates/goth) library under the source's name (`services/auth/source/oauth2/providers.go`, `createProvider`). Its redirect URI is `<ROOT_URL>/user/oauth2/<source name>/callback`. Because every provider gets its own callback, Forgejo already has the per-provider redirect URIs that protect against mix-up attacks.
- **The button.** The sign-in page (`routers/web/auth/auth.go:174`, `SignIn`) links each source to `GET /user/oauth2/{provider}` (`routers/web/web.go:884`), which is handled by `SignInOAuth` (`routers/web/auth/oauth.go:955`). That handler:
  1. stores `redirect_to` and the `prompt` choice in the session;
  2. tries a shortcut where it reuses an existing goth session;
  3. calls `generateCodeChallenge` (`oauth.go:1510`), which stores a PKCE verifier in the session for providers that support it;
  4. calls `Source.Callout` (`services/auth/source/oauth2/source_callout.go:16`). That calls `gothic.GetAuthURL`, which creates the `state` (`gothic.SetState`, `init.go:51`, a UUID), saves goth's session (state included) in Forgejo's session store, and returns the provider URL. `Callout` then appends the PKCE parameters and **redirects**. If goth doesn't know the source yet, for example because the provider was unreachable at startup, `SignInOAuth` reloads the sources and tries again.
- **The callback.** `SignInOAuthCallback` (`oauth.go:1016`) completes the goth session (the state check, the code exchange with the PKCE verifier) and signs the user in, links them, or registers them.
- **CSRF.** Forgejo 17 doesn't use CSRF tokens. `verifyAuthWithOptions` (`web.go:249`) applies Go's [`http.CrossOriginProtection`](https://pkg.go.dev/net/http#CrossOriginProtection), which rejects unsafe requests whose `Sec-Fetch-Site` (or `Origin`) says they came from another site. Routes that set `DisableCSRF` (`ignoreCSRF`) or `SignOutRequired` (`reqSignOut`) skip it.

So the seam is step 4: `Callout` builds the URL and then redirects. The patch makes that step return the URL instead, and adds an endpoint that hands the URL to the extension.

## The patch

[`0001-feat-hoom-sign-in-start-endpoint.patch`](0001-feat-hoom-sign-in-start-endpoint.patch) adds 440 lines and removes 26, about half of them tests:

| File | Change |
| --- | --- |
| `services/auth/source/oauth2/source_callout.go` | `Source.Callout` (build the URL, redirect) becomes `Source.AuthURL` (build the URL, return it). |
| `routers/web/auth/oauth.go` | Steps 3–4 of `SignInOAuth`, including the reload-and-retry, move into `oAuth2AuthURL(ctx, source, prompt)`. `SignInOAuth` redirects to its result, so the buttons behave as before. |
| `services/auth/source/oauth2/hoom.go` | Which provider origin each source answers to (see below), plus `ParseHoomProvider` to normalize the origin the extension sends. |
| `routers/web/auth/hoom.go` | `HoomStart`, the start endpoint, and `setHoomLoginData`, which provides the tag's content. |
| `routers/web/auth/auth.go` | `SignIn` and `SignInPost` call `setHoomLoginData`. |
| `routers/web/web.go` | `POST /user/hoom/start`. |
| `…/oauth2/hoom_test.go`, `tests/integration/hoom_test.go` | A unit test for origin parsing, and an integration test in Forgejo's usual style: 415 for non-JSON, 403 cross-site, 400 for unknown providers, and the start endpoint's URL completing through the normal callback with the PKCE verifier it stored. |

### Which source is "https://idp.example"?

hoom identifies a provider by origin only, so the patch needs an origin for each active OAuth2 source:

- **OpenID Connect sources:** the origin of the configured discovery URL. That's where the extension will look for the discovery document. It's read from the configuration rather than from goth, so a provider that was down when Forgejo started is still listed; starting the login re-registers it through the same retry as the buttons use.
- **Sources with a custom authorization URL** (GitLab/GitHub Enterprise and similar): that URL's origin.
- **Other built-in providers** (GitHub, GitLab.com, Discord, …): the origin of the URL goth would send the user to. Building it is local and stores nothing.
- **Twitter** (OAuth 1.0a) is skipped. hoom is for OAuth2/OIDC, and starting an OAuth 1 attempt makes a network request.
- **Shared origins.** If several sources share an origin (two Keycloak realms on one host, for example), none of them is offered, and a warning is logged. The extension couldn't tell them apart.

The extension still has to find each provider's authorization endpoint itself. For OIDC providers that means a discovery document at `<origin>/.well-known/openid-configuration`, or a `discovery` URL in the provider's own `hoom-identity` tag. For GitHub, Google, Microsoft and Apple, the extension ships a table. A Keycloak realm (`https://kc.example/realms/x/.well-known/…`) works only if Keycloak advertises it in its tag.

### The start endpoint

`HoomStart` (`POST /user/hoom/start`):

1. Responds 415 unless the body is `application/json`, and 400 if it doesn't parse.
2. Normalizes `provider` to an origin and looks it up among the active sources. If it isn't there: 400 `{"error":"… isn't a sign-in provider here"}`.
3. Records the attempt as not silent, as `SignInOAuth` does.
4. Calls `oAuth2AuthURL`, the same code the button uses: the PKCE verifier and goth's state go into the session.
5. Responds `{"authorization_url": "..."}`. If the provider can't be reached: 502 with an error.

Two deliberate differences from the button:

- **No `redirect_to` handling.** `/user/login?redirect_to=…` already stored it in a cookie when the sign-in page loaded (`CheckAutoLogin`).
- **No "reuse an existing goth session" shortcut.** That shortcut ends in a sign-in redirect, which can't be returned as JSON; the user goes through the provider instead.

### CSRF

The route keeps Forgejo's cross-origin protection: it's registered with `verifyAuthWithOptions(&common.VerifyOptions{})`, which signs nobody in and requires nothing, but still runs `CrossOriginProtection`. It also accepts only JSON. Together:

- **Cross-site attacks fail.** A cross-site page can't send `application/json` without a CORS preflight, which Forgejo doesn't answer. Form posts and `sendBeacon` can only send form or text types, which get 415. A browser that does send the request marks it `Sec-Fetch-Site: cross-site`, which gets 403.
- **The extension gets through.** Its content script calls `fetch` from inside the page, with `credentials: "same-origin"`. That request is same-origin (it has to be, or the session cookie wouldn't be sent and the login couldn't be bound to the session), so it passes.

Even a forged request could only start a login and overwrite a pending one. The result is returned to the caller, who can't read it cross-origin.

### The tag

Forgejo renders `templates/custom/header.tmpl` inside `<head>` on every page (`templates/base/head.tmpl:29`), and an instance can override it from its custom directory without patching templates. The patch sets `ctx.Data["HoomLogin"]` only on the sign-in page, and only if a source is offered. [`header.tmpl`](header.tmpl) renders it:

```
{{if .HoomLogin}}<meta name="hoom-login" content="{{.HoomLogin}}">{{end}}
```

`html/template` escapes the JSON for the attribute, and the extension reads it back with `getAttribute`. The template is also the on/off switch: without it, nothing on the site advertises hoom, although the endpoint still exists. A real upstream change would put this line in `templates/base/head.tmpl` instead.

## Step by step

### 1. Get the source and apply the patch

```sh
git clone --depth 1 --branch v17.0.1 https://codeberg.org/forgejo/forgejo.git
cd forgejo
git apply /path/to/hoom/docs/guides/forgejo/0001-feat-hoom-sign-in-start-endpoint.patch
```

### 2. Build

For a real deployment, follow Forgejo's build docs (`make build`, which needs Node for the frontend). To try the integration out, the backend is enough:

```sh
CGO_ENABLED=1 go build -tags 'sqlite sqlite_unlock_notify' -o forgejo .
```

sqlite needs cgo. If there's no `gcc` on PATH, Go quietly turns cgo off and the binary fails at startup with "go-sqlite3 requires cgo"; set `CC=cc` (or whatever your compiler is called).

### 3. Install the template

Copy `docs/guides/forgejo/header.tmpl` to `<custom path>/templates/custom/header.tmpl`. The custom path is `$FORGEJO_CUSTOM`, `--custom-path`, or `custom/` under the work path. If you already have a `header.tmpl`, add the line to it instead. Restart Forgejo.

### 4. Configure a provider

Add an OpenID Connect source as usual. In the admin UI, use "Authentication sources" → OAuth2 → OpenID Connect. Or use the CLI:

```sh
forgejo admin auth add-oauth --name myidp --provider openidConnect \
    --key <client id> --secret <client secret> \
    --auto-discover-url https://idp.example/.well-known/openid-configuration
```

At the provider, register `<ROOT_URL>/user/oauth2/myidp/callback` as the redirect URI. Nothing changes for hoom. `add-oauth` fetches the discovery document, so the provider has to be reachable when you run it.

### 5. Check it

Open `/user/login` and view the source: `<head>` should contain `<meta name="hoom-login" content="{&#34;providers&#34;:[&#34;https://idp.example&#34;],&#34;start&#34;:&#34;/user/hoom/start&#34;}">`.

Then check the start endpoint the way the extension calls it, from a session that has loaded the sign-in page (so it has Forgejo's session cookie):

```sh
jar=$(mktemp)
curl -s -c "$jar" -o /dev/null https://forge.example/user/login
curl -s -b "$jar" -H 'Content-Type: application/json' \
    -d '{"provider":"https://idp.example"}' https://forge.example/user/hoom/start
```

The response should be `{"authorization_url":"..."}`, and the URL should start with the `authorization_endpoint` in `https://idp.example/.well-known/openid-configuration`. That's the check the extension makes before navigating. Also check the refusals:

- `-H 'Content-Type: text/plain'` gives 415;
- a provider that isn't configured gives 400 with `{"error":...}`.

Two things you may notice that come from Forgejo, not the patch (the buttons behave the same way):

- **No nonce** in the authorization URL. goth's OpenID Connect provider doesn't send one. With PKCE and the session-bound `state`, the code can't be injected anyway, but a nonce would be an improvement for goth.
- **A replayed callback gives 500.** Forgejo answers a callback with no matching goth session with a server error page ("could not find a matching session for this request"). It doesn't sign anyone in; it's just the wrong status code.

### 6. Try it with the extension

Install the extension (see the readme), sign in at your provider, and register the account from the hoom button there. Then open Forgejo's sign-in page: the button shows `IN`, and picking the account takes you through the provider and back, signed in.

## Doing the same in another Go app

**goth-based apps** (Gitea and other Forgejo-like codebases) have the same seam: `gothic.GetAuthURL` returns the URL, so the patch carries over almost unchanged. Check how the app does CSRF: token middleware has to exempt the route, with the JSON-only rule as the justification.

**`golang.org/x/oauth2` + `github.com/coreos/go-oidc`**: wherever you now call `http.Redirect(w, r, cfg.AuthCodeURL(...), 302)`, add a sibling:

```go
// providers maps a provider origin (as hoom sends it) to your existing config
// for that provider, including its redirect URI (one per provider)
func hoomStart(w http.ResponseWriter, r *http.Request) {
	fail := func(status int, msg string) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(status)
		json.NewEncoder(w).Encode(map[string]string{"error": msg})
	}
	// JSON only: cross-site pages can't send it without a CORS preflight, so no CSRF token is needed
	if mt, _, err := mime.ParseMediaType(r.Header.Get("Content-Type")); err != nil || mt != "application/json" {
		fail(http.StatusUnsupportedMediaType, "expected application/json")
		return
	}
	var req struct {
		Provider string `json:"provider"`
	}
	if err := json.NewDecoder(io.LimitReader(r.Body, 64<<10)).Decode(&req); err != nil {
		fail(http.StatusBadRequest, "invalid body")
		return
	}
	p, ok := providers[normalizeOrigin(req.Provider)]
	if !ok {
		fail(http.StatusBadRequest, "unknown provider")
		return
	}
	// Exactly what your login button handler does, minus the redirect
	state, nonce, verifier := rand.Text(), rand.Text(), oauth2.GenerateVerifier()
	saveLoginAttempt(w, r, attempt{Provider: p.Key, State: state, Nonce: nonce, Verifier: verifier})
	url := p.OAuth2.AuthCodeURL(state, oidc.Nonce(nonce), oauth2.S256ChallengeOption(verifier))
	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(map[string]string{"authorization_url": url})
}
```

Then render the tag from the same `providers` map on your sign-in page. Your callback stays as it is. If it doesn't already check that the callback belongs to the provider the attempt started with, make it (one redirect URI per provider is the simplest way).

## Why this doesn't cover open federation

hoom also lets an RP accept providers it has never heard of (`"open": true`): the RP registers itself with the provider at login time, using OIDC Dynamic Client Registration ([relying-party.md](../../relying-party.md#dynamic-providers-open)). Forgejo can't do that as it stands, and the gap is bigger than an endpoint:

- **Sources are admin objects.** Every provider is an admin-created row with credentials, which also shows up as a button and in the admin UI. Open mode would mean unauthenticated visitors cause new provider records to be created. Forgejo would need a separate kind of "dynamic" source: hidden, rate-limited, and with its own policy (allowed issuers, whether new users may register through it, cleanup).
- **No client-side registration.** Neither goth nor Forgejo implements RFC 7591 registration as a client.
- **Arbitrary outbound requests.** Discovery, registration, token and JWKS requests would go to hosts the user picked. They need a client that refuses private and loopback addresses (checked at connect time) with timeouts and size limits. goth uses a plain `http.Client`.
- **Identity is already right.** Forgejo keys external accounts by (source, provider user id), which is the `(issuer, subject)` rule as long as one dynamic source maps to one issuer. Its email-based account linking (`ACCOUNT_LINKING = auto`) would have to be off for dynamic sources, because any provider can claim any email.

That's a feature proposal for Forgejo rather than an integration patch. For a self-hosted community forge it may well be worth proposing.
