<img src="source/logo.svg" alt="hoom" align="right">

hoom is a browser extension that remembers your accounts, and remembers which account you've used to log in where. It doesn't handle any credentials, it just replaces the html button that initiates logins.

- If you use hoom, a malicious website can't trick you into pressing a "sign in with Google" button that takes you to a phishing page
- Avoid mistakes like choosing the "Apple" sign in and accidentally creating a new account when you used "Google" previously

It's built around OIDC (the most common login protocol) and supports open login too (e.g. bring your own identity provider).

Limitations:

- Requires website support - see below. Note that this has built in shims for some identity providers like Google and Github, so you can use it today even without official support.

In the long term, ideally, websites would have _no_ social login buttons to remove any chance of mis-login.

# Usage

1. Install the extension for your browser
2. Log in to your identity provider. The extension icon will light up. Click it to register the login (stores the provider and the account you logged in with).
3. Go to a website you want to log in to. The extension icon will light up. Click it and select the account you want to use.

That's it!

## Adding login support to your website

Add this tag to your website (the front page, what you see when you're logged out):

```html
<meta name="hoom-login" content='{"providers":["https://accounts.example.com"],"initiate_login_uri":"/oidc/initiate"}'>
```

(content attribute spec [here](./source/generated/schema/login_meta.json))

- `providers` (optional, default `[]`): A list of identity provider issuers (see the next section; origins for OAuth 2 providers) that can be used to log into this website. This is used to filter the choices the user sees in the popup, and provide suggestions for registering new providers.
- `open` (optional, default `false`): Allow any provider that supports open login (like self hosted identity providers - see [OpenID Connect Dynamic Client Registration](https://openid.net/specs/openid-connect-registration-1_0.html)).
- `initiate_login_uri` (required): your [third party login initiation](https://openid.net/specs/openid-connect-core-1_0.html#ThirdPartyInitiatedLogin) endpoint, on the same origin as the page. When the user picks an account, hoom navigates the tab to it with `iss` (the provider's issuer) and `login_hint` (the account) query parameters.

### Built in providers

hoom has built in shims for these providers. To offer them, put these values in `providers`; hoom sends the same value as `iss`.

| Provider | Issuer                         |
| -------- | ------------------------------ |
| Google   | `https://accounts.google.com`  |
| Apple    | `https://appleid.apple.com`    |
| GitHub   | `https://github.com` (OAuth 2) |

## If you run an identity provider, or maintain identity provider software

Once the user has logged in (e.g. for account management, or after an explicit "register in hoom" flow), include this in the response html:

```html
<meta name="hoom-provider-account" content='{"account_id":"alice","display_name":"Alice","icon_url":"/icon.svg"}'>
```

(content attribute spec [here](./source/generated/schema/provider_account_meta.json))

- `account_id` (required): The id for the account, or for the identity if the provider offers several per account. This is local to the provider. The extension passes it to the provider as `login_hint` at sign-in.
- `display_name` (optional): This is a human readable account name for the login popup.
- `icon_url` (optional): An icon to show in the login menu for the account. Defaults to the page's `<link rel="icon">`, then `/favicon.ico`.
- `issuer` (optional): The provider's OIDC issuer, if it isn't the page's origin.

# Relation to FedCM

There's a browser proposal called FedCM that has similar goals. I made this despite that, because I want a solution now and after four years only Chrome supports it.

FedCM requires a new login protocol, whereas this works with normal OIDC.

# Security holes

This fills an important security hole, but still has some risks:

- A malicious website could pose as a legitimate identity provider and get a user to register it. The only measure against impersonation is the URL - the provider's offered name and icon can be mimicked as well.

  I'm hoping that for more vulnerable users, a trusted acquaintance can help them register their initial provider, and set the "disable registration" option in settings to prevent malicious sites from prompting them to register.

  But to some extent I think this gap is unavoidable without a centralized authority, and I'm hoping this is a smaller gap than before.
