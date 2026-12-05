{
  const presentation = window.hoomPresentation;
  addEventListener("DOMContentLoaded", (_) => {
    const icon =
      "data:image/svg+xml," +
      encodeURIComponent(
        `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="#4a8"/></svg>`,
      );

    const pageMain = presentation.contPage({
      title: "hoom",
      menu: [presentation.leafMenuButtonManage({}).root],
      children: [
        presentation.contSection({
          title: "Register account",
          children: [
            presentation.leafAccountDisplay({
              icon: icon,
              name: "Alice",
              detail: "https://accounts.example.com",
            }),
            presentation.leafNotice({
              text: "Registering stores this account in the extension so you can sign in to sites that accept this provider.",
            }).root,
            presentation.contButtonRow({
              children: [
                presentation.leafButton({ text: "Add account", primary: true })
                  .root,
              ],
            }).root,
          ].map((x) => ("root" in x ? x.root : x)),
        }).root,
        presentation.contSection({
          title: "Register account",
          children: [
            presentation.leafAccountDisplay({
              icon: icon,
              name: "GitHub",
              detail: "https://github.com",
            }).root,
            presentation.leafNotice({
              text: "GitHub doesn't publish hoom tags yet, but this is its sign-in origin, so you can register an account here by hand. The account is only used as a login hint.",
            }).root,
            presentation.leafInput({
              placeholder: "GitHub username",
              value: "octocat",
            }).root,
            presentation.contButtonRow({
              children: [
                presentation.leafButton({ text: "Add account", primary: true })
                  .root,
              ],
            }).root,
          ],
        }).root,
        presentation.contSection({
          title: "Sign in",
          children: [
            presentation.contList({
              children: [
                presentation.leafAccountButton({
                  icon: icon,
                  name: "Alice",
                  detail: "https://accounts.example.com",
                  faded: false,
                }).root,
                presentation.leafAccountButton({
                  name: "bob@other.example",
                  detail: "https://login.other.example",
                  faded: true,
                }).root,
                presentation.leafAccountButton({
                  icon: icon,
                  name: "A very long account name that should be cut off with an ellipsis",
                  detail:
                    "https://a.very.long.provider.origin.example.com.that.does.not.fit",
                  faded: true,
                }).root,
                presentation.leafSuggestionButton({
                  name: "Register a GitHub account",
                  detail: "https://github.com",
                }).root,
              ],
            }).root,
            presentation.leafErrBlock({
              data: "Error: Refusing to navigate: authorization URL https://evil.example/x does not match provider's authorization endpoint https://accounts.example.com/authorize",
            }).root,
          ],
        }).root,
        presentation.contSection({
          title: "Sign in",
          children: [
            presentation.leafNotice({
              text: "This site accepts hoom login, but you have no registered accounts with its providers. Sign in at one of them, then open hoom there (or use the options page) to register.",
            }).root,
            presentation.contList({
              children: [
                presentation.leafSuggestionButton({
                  name: "Register an account",
                  detail: "https://accounts.example.com",
                }).root,
              ],
            }).root,
          ],
        }).root,
        presentation.leafNotice({
          text: "This page doesn't offer hoom registration or login.",
        }).root,
        presentation.leafAsyncBlock({}).root,
      ],
    }).root;

    const row = presentation.contAccountRow({
      icon: icon,
      name: "Alice",
      detail: "https://accounts.example.com",
    });
    row.delete.addEventListener("click", () => row.root.remove());
    const pageManage = presentation.contPage({
      title: "hoom: registered accounts",
      menu: [],
      children: [
        presentation.contList({
          children: [
            row.root,
            presentation.contAccountRow({
              name: "bob@other.example",
              detail: "https://login.other.example",
            }).root,
          ],
        }).root,
        presentation.contSection({
          title: "Register by hand",
          children: [
            presentation.leafNotice({
              text: "These providers don't publish hoom tags yet. Pick one and enter the account you sign in with there; it's only used as a login hint, the provider still asks you to sign in.",
            }).root,
            presentation.leafSelect({
              options: [
                "Google (https://accounts.google.com)",
                "GitHub (https://github.com)",
              ],
            }).root,
            presentation.leafInput({
              placeholder: "Google account email",
              value: "",
            }).root,
            presentation.contButtonRow({
              children: [
                presentation.leafButton({ text: "Add account", primary: true })
                  .root,
              ],
            }).root,
          ],
        }).root,
      ],
    }).root;

    const roots = [
      presentation.contRoot({ popup: true, children: [pageMain] }).root,
      presentation.contRoot({ popup: false, children: [pageManage] }).root,
    ];
    for (const r of roots) {
      r.style.border = "1px dashed gray";
      r.style.margin = "0.5cm";
    }
    document.body.style.display = "flex";
    document.body.style.flexWrap = "wrap";
    document.body.style.alignItems = "flex-start";
    document.body.append(...roots);
  });
}
