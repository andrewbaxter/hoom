<p align="center"><img src="source/logo.svg" alt="Hoom" height="189"></p>

hoom is a browser extension that remembers your accounts, and remembers which account you've used to log in where.

- If you use hoom, a malicious website can't trick you into pressing a "sign in with Google" button that takes you to a phishing page
- Avoid mistakes like choosing the "Apple" sign in and accidentally creating a new account when you used "Google" previously

It's built around OIDC (the most common login protocol) and supports open login too (e.g. bring your own identity provider).

Er, it will do these things when websites add support. It has some built in shims for major identity providers (Google, Github) so you can use it right away.

# Usage

1. Log in to your identity provider. The extension icon will light up. Click it to register the login (stores the provider and the account you logged in with).
2. Go to a website you want to log in to. The extension icon will light up. Click it and select the account you want to use.

That's it!

# Adding support to your service

## If you have a website that needs login

## If you run an identity provider, or maintain identity provider software

# Relation to FedCM

There's a browser proposal called FedCM that has similar goals. I made this despite that, because I want a solution now and after four years only Chrome supports it.

FedCM requires a new login protocol, whereas this works with normal OIDC.

# Security holes

This fills an important security hole, but still has some risks:

- A malicious website could pose as a legitimate identity provider and get a user to register it. The only measure against impersonation is the URL - the provider's offered name and icon can be mimicked as well.

  I think this gap is unavoidable without a centralized authority. I'm hoping that for more vulnerable users, a trusted acquaintance can help them register their initial provider, and set the "disable registration" option in settings to prevent malicious sites from prompting them from registering.
