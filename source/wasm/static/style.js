{
  const presentation = /** @type {Presentation} */ ({});
  const scriptUrl = /** @type {HTMLScriptElement} */ (document.currentScript)
    .src;

  const notnull = /** @type {<T>(x: T | null | undefined) => T} */ (x) => {
    if (x == null) {
      throw Error();
    }
    return x;
  };

  const e = /** @type {
    <N extends keyof HTMLElementTagNameMap>(
      name: N,
      args: Partial<HTMLElementTagNameMap[N]>,
      args2: {
        styles_?: string[];
        children_?: Element[];
      }
    ) => HTMLElementTagNameMap[N]
  } */ (name, args1, args2) => {
    const out = document.createElement(name);
    if (args1 != null) {
      for (const [k, v] of Object.entries(args1)) {
        // @ts-ignore
        out[k] = v;
      }
    }
    if (args2.children_ != null) {
      for (const c of args2.children_) {
        out.appendChild(c);
      }
    }
    if (args2.styles_ != null) {
      for (const c of args2.styles_) {
        out.classList.add(c);
      }
    }
    return out;
  };

  const globalStyle = new CSSStyleSheet();
  document.adoptedStyleSheets.push(globalStyle);
  globalStyle.insertRule(`:root {}`);
  const globalStyleRoot = /** @type { CSSStyleRule } */ (
    globalStyle.cssRules[globalStyle.cssRules.length - 1]
  ).style;
  const lightClause = "(prefers-color-scheme: light)";
  const globalStyleMediaLight =
    /** @type { CSSMediaRule } */
    (globalStyle.cssRules[globalStyle.insertRule(`@media ${lightClause} {}`)]);
  const globalStyleLight =
    /** @type { CSSStyleRule} */
    (
      globalStyleMediaLight.cssRules[
        globalStyleMediaLight.insertRule(":root {}")
      ]
    ).style;
  const globalStyleMediaDark =
    /** @type { CSSMediaRule } */
    (
      globalStyle.cssRules[
        globalStyle.insertRule(`@media not ${lightClause} {}`)
      ]
    );
  const globalStyleDark =
    /** @type { CSSStyleRule} */
    (globalStyleMediaDark.cssRules[globalStyleMediaDark.insertRule(":root {}")])
      .style;

  const v = /** @type {(id: string, v: string) => string} */ (id, val) => {
    const name = `--${id}`;
    globalStyleRoot.setProperty(name, val);
    return `var(${name})`;
  };

  const vs = /** @type {(id:String, light: string, dark: string) => string} */ (
    id,
    light,
    dark,
  ) => {
    const name = `--${id}`;
    globalStyleLight.setProperty(name, light);
    globalStyleDark.setProperty(name, dark);
    return `var(${name})`;
  };

  const uniq = /** @type {(args: string|string[]) => string} */ (args) => {
    /** @type {string[]} */
    var args1;
    if (typeof args == "string") {
      args1 = [args];
    } else {
      args1 = args;
    }
    const lines = [];
    for (const e of notnull(new Error().stack).matchAll(/(\d+):\d+/g)) {
      lines.push(`${e[1]}`);
    }
    let uniq = [lines[1]];
    uniq.push(...args1.map((x) => x.replaceAll(/[^_a-zA-Z0-9]/g, "_")));
    return `r${uniq.join("_")}`;
  };
  /** @type { Set<string> } */
  const staticStyles = new Set();
  const s = /** @type {(
    id: string|string[],
    f: { [s: string]: (r: CSSStyleDeclaration) => void }
  ) => string} */ (id, f) => {
    let id1 = uniq(id);
    if (staticStyles.has(id1)) {
      return id1;
    }
    for (const [p, f1] of Object.entries(f)) {
      const suffix = p;
      globalStyle.insertRule(`.${id1}${suffix} {}`, 0);
      f1(/** @type { CSSStyleRule } */ (globalStyle.cssRules[0]).style);
    }
    staticStyles.add(id1);
    return id1;
  };

  const varCBackground = vs("background", "rgb(250, 250, 248)", "rgb(40, 42, 46)");
  const varCBackgroundRaised = vs(
    "background-raised",
    "rgb(255, 255, 255)",
    "rgb(52, 55, 60)",
  );
  const varCBackgroundHover = vs(
    "background-hover",
    "rgb(236, 238, 244)",
    "rgb(64, 68, 76)",
  );
  const varCForeground = vs("foreground", "rgb(30, 30, 34)", "rgb(228, 228, 224)");
  const varCForegroundMuted = vs(
    "foreground-muted",
    "rgb(110, 112, 120)",
    "rgb(150, 152, 158)",
  );
  const varCForegroundError = vs(
    "foreground-error",
    "rgb(180, 40, 40)",
    "rgb(255, 120, 110)",
  );
  const varCBorder = vs("border", "rgb(214, 216, 222)", "rgb(80, 84, 92)");
  const varCAccent = vs("accent", "rgb(40, 90, 190)", "rgb(120, 160, 250)");
  const varCAccentForeground = vs(
    "accent-foreground",
    "rgb(255, 255, 255)",
    "rgb(20, 24, 40)",
  );
  const varSPad = v("pad", "0.35cm");
  const varSGap = v("gap", "0.2cm");
  const varSRadius = v("radius", "0.15cm");
  const varSIcon = v("icon", "0.9cm");

  const iconFontFamily = "hoom-icons";
  globalStyle.insertRule(
    `@font-face { font-family: "${iconFontFamily}"; src: url("${new URL("fonts/icons.ttf", scriptUrl).href}") format("truetype"); font-display: block; }`,
    globalStyle.cssRules.length,
  );
  const iconStyle = s("icon", {
    "": (s) => {
      s.fontFamily = iconFontFamily;
      s.fontStyle = "normal";
      s.fontWeight = "normal";
      s.lineHeight = "1";
      s.display = "inline-block";
    },
  });
  const icon = /** @type {(glyph: string) => HTMLElement} */ (glyph) =>
    e(
      "span",
      { textContent: glyph, ariaHidden: "true" },
      { styles_: [iconStyle] },
    );

  const vboxStyle = s("vbox", {
    "": (s) => {
      s.display = "flex";
      s.flexDirection = "column";
      s.alignItems = "stretch";
    },
  });
  const hboxStyle = s("hbox", {
    "": (s) => {
      s.display = "flex";
      s.flexDirection = "row";
      s.alignItems = "center";
    },
  });
  const gapStyle = s("gap", {
    "": (s) => {
      s.gap = varSGap;
    },
  });

  const classStateHidden = s("state_hidden", {
    "": (s) => {
      s.setProperty("display", "none", "important");
    },
  });
  presentation.classStateHidden = () => ({ value: classStateHidden });

  const classStateThinking = s("state_thinking", {
    "": (s) => {
      s.opacity = "0.5";
      s.pointerEvents = "none";
    },
  });
  presentation.classStateThinking = () => ({ value: classStateThinking });

  presentation.contRoot = (args) => ({
    root: e(
      "div",
      {},
      {
        styles_: [
          vboxStyle,
          args.popup
            ?
              s("root_popup", {
                "": (s) => {
                  s.width = "9.5cm";
                  s.minHeight = "4cm";
                  s.maxHeight = "14cm";
                  s.overflowY = "auto";
                },
              })
            :
              s("root_page", {
                "": (s) => {
                  s.maxWidth = "16cm";
                  s.margin = "0 auto";
                  s.minHeight = "100vh";
                },
              }),
        ],
        children_: args.children,
      },
    ),
  });

  presentation.contPage = (args) => ({
    root: e(
      "div",
      {},
      {
        styles_: [vboxStyle],
        children_: [
          e(
            "div",
            {},
            {
              styles_: [
                hboxStyle,
                s("page_head", {
                  "": (s) => {
                    s.padding = `calc(${varSPad} * 0.6) ${varSPad}`;
                    s.borderBottom = `1px solid ${varCBorder}`;
                    s.background = varCBackgroundRaised;
                    s.position = "sticky";
                    s.top = "0";
                    s.gap = varSGap;
                  },
                }),
              ],
              children_: [
                e(
                  "h1",
                  { textContent: args.title },
                  {
                    styles_: [
                      s("page_title", {
                        "": (s) => {
                          s.flexGrow = "1";
                          s.fontWeight = "600";
                          s.fontSize = "13pt";
                        },
                      }),
                    ],
                  },
                ),
                ...args.menu,
              ],
            },
          ),
          e(
            "div",
            {},
            {
              styles_: [
                vboxStyle,
                s("page_body", {
                  "": (s) => {
                    s.padding = varSPad;
                    s.gap = `calc(${varSPad} * 1.2)`;
                  },
                }),
              ],
              children_: args.children,
            },
          ),
        ],
      },
    ),
  });

  presentation.contSection = (args) => ({
    root: e(
      "section",
      {},
      {
        styles_: [vboxStyle, gapStyle],
        children_: [
          e(
            "h2",
            { textContent: args.title },
            {
              styles_: [
                s("section_title", {
                  "": (s) => {
                    s.fontSize = "9pt";
                    s.fontWeight = "600";
                    s.textTransform = "uppercase";
                    s.letterSpacing = "0.05em";
                    s.color = varCForegroundMuted;
                  },
                }),
              ],
            },
          ),
          ...args.children,
        ],
      },
    ),
  });

  presentation.contList = (args) => ({
    root: e(
      "div",
      {},
      {
        styles_: [
          vboxStyle,
          s("list", {
            "": (s) => {
              s.border = `1px solid ${varCBorder}`;
              s.borderRadius = varSRadius;
              s.background = varCBackgroundRaised;
              s.overflow = "hidden";
            },
            "> * + *": (s) => {
              s.borderTop = `1px solid ${varCBorder}`;
            },
          }),
        ],
        children_: args.children,
      },
    ),
  });

  presentation.contButtonRow = (args) => ({
    root: e(
      "div",
      {},
      {
        styles_: [
          hboxStyle,
          gapStyle,
          s("button_row", {
            "": (s) => {
              s.justifyContent = "flex-end";
              s.flexWrap = "wrap";
            },
          }),
        ],
        children_: args.children,
      },
    ),
  });

  globalStyle.insertRule(
    `@keyframes hoom_pulse { from { opacity: 0.3; } to { opacity: 1; } }`,
    globalStyle.cssRules.length,
  );
  presentation.leafAsyncBlock = () => ({
    root: e(
      "div",
      { textContent: "Loading…" },
      {
        styles_: [
          s("async_block", {
            "": (s) => {
              s.color = varCForegroundMuted;
              s.padding = varSPad;
              s.textAlign = "center";
              s.animation = "hoom_pulse 0.8s ease-in-out infinite alternate";
            },
          }),
        ],
      },
    ),
  });

  const errStyle = s("err", {
    "": (s) => {
      s.color = varCForegroundError;
      s.fontSize = "10pt";
      s.whiteSpace = "pre-wrap";
      s.userSelect = "text";
    },
  });
  presentation.leafErrBlock = (args) => ({
    root: e("div", { textContent: args.data }, { styles_: [errStyle] }),
  });

  presentation.leafText = (args) => ({
    root: e(
      "p",
      { textContent: args.text },
      {
        styles_: [
          s("text", {
            "": (s) => {
              s.lineHeight = "1.4";
            },
          }),
        ],
      },
    ),
  });

  presentation.leafNotice = (args) => ({
    root: e(
      "p",
      { textContent: args.text },
      {
        styles_: [
          s("notice", {
            "": (s) => {
              s.color = varCForegroundMuted;
              s.fontSize = "10pt";
              s.lineHeight = "1.4";
            },
          }),
        ],
      },
    ),
  });

  const buttonStyle = s("button", {
    "": (s) => {
      s.padding = `calc(${varSPad} * 0.45) calc(${varSPad} * 0.9)`;
      s.borderRadius = varSRadius;
      s.border = `1px solid ${varCBorder}`;
      s.background = varCBackgroundRaised;
      s.fontWeight = "500";
    },
    ":hover": (s) => {
      s.background = varCBackgroundHover;
    },
    ":focus-visible": (s) => {
      s.outline = `2px solid ${varCAccent}`;
    },
  });
  const buttonPrimaryStyle = s("button_primary", {
    "": (s) => {
      s.background = varCAccent;
      s.borderColor = varCAccent;
      s.color = varCAccentForeground;
    },
    ":hover": (s) => {
      s.filter = "brightness(1.1)";
      s.background = varCAccent;
    },
  });
  presentation.leafButton = (args) => ({
    root: e(
      "button",
      { textContent: args.text },
      {
        styles_: [buttonStyle, ...(args.primary ? [buttonPrimaryStyle] : [])],
      },
    ),
  });

  presentation.leafInput = (args) => ({
    root: e(
      "input",
      {
        type: "text",
        placeholder: args.placeholder,
        value: args.value,
        autocomplete: "off",
        spellcheck: false,
      },
      {
        styles_: [
          s("input", {
            "": (s) => {
              s.padding = `calc(${varSPad} * 0.45) calc(${varSPad} * 0.7)`;
              s.borderRadius = varSRadius;
              s.border = `1px solid ${varCBorder}`;
              s.background = varCBackgroundRaised;
              s.width = "100%";
            },
            ":focus-visible": (s) => {
              s.outline = `2px solid ${varCAccent}`;
            },
            "::placeholder": (s) => {
              s.color = varCForegroundMuted;
            },
          }),
        ],
      },
    ),
  });

  presentation.leafSelect = (args) => ({
    root: e(
      "select",
      {},
      {
        styles_: [
          s("select", {
            "": (s) => {
              s.padding = `calc(${varSPad} * 0.45) calc(${varSPad} * 0.7)`;
              s.borderRadius = varSRadius;
              s.border = `1px solid ${varCBorder}`;
              s.background = varCBackgroundRaised;
              s.color = varCForeground;
              s.width = "100%";
            },
            ":focus-visible": (s) => {
              s.outline = `2px solid ${varCAccent}`;
            },
          }),
        ],
        children_: args.options.map((o) => e("option", { textContent: o }, {})),
      },
    ),
  });

  presentation.leafLink = (args) => ({
    root: e(
      "a",
      {
        textContent: args.text,
        href: args.link,
        target: "_blank",
        rel: "noopener noreferrer",
      },
      {
        styles_: [
          s("link", {
            "": (s) => {
              s.color = varCAccent;
              s.textDecoration = "underline";
              s.cursor = "pointer";
            },
          }),
        ],
      },
    ),
  });

  const menuButtonStyle = s("menu_button", {
    "": (s) => {
      s.width = "0.8cm";
      s.height = "0.8cm";
      s.borderRadius = varSRadius;
      s.display = "flex";
      s.alignItems = "center";
      s.justifyContent = "center";
      s.fontSize = "14pt";
      s.color = varCForegroundMuted;
    },
    ":hover": (s) => {
      s.background = varCBackgroundHover;
      s.color = varCForeground;
    },
  });
  presentation.leafMenuButtonManage = () => ({
    root: e(
      "button",
      { title: "Manage registered accounts", ariaLabel: "Manage registered accounts" },
      { styles_: [menuButtonStyle], children_: [icon(hoomIcons.settings)] },
    ),
  });

  const accountInner = /** @type {(args: { icon?: string, name: string, detail: string }) => HTMLElement[]} */ (
    args,
  ) => {
    /** @type {HTMLElement} */
    let icon;
    if (args.icon != null) {
      icon = e(
        "img",
        { src: args.icon, alt: "" },
        {
          styles_: [
            s("account_icon", {
              "": (s) => {
                s.width = varSIcon;
                s.height = varSIcon;
                s.borderRadius = varSRadius;
                s.objectFit = "contain";
                s.background = varCBackground;
              },
            }),
          ],
        },
      );
    } else {
      icon = e(
        "div",
        { textContent: (args.name.trim()[0] ?? "?").toUpperCase() },
        {
          styles_: [
            s("account_icon_placeholder", {
              "": (s) => {
                s.width = varSIcon;
                s.height = varSIcon;
                s.borderRadius = varSRadius;
                s.background = varCBackgroundHover;
                s.color = varCForegroundMuted;
                s.display = "flex";
                s.alignItems = "center";
                s.justifyContent = "center";
                s.fontWeight = "600";
              },
            }),
          ],
        },
      );
    }
    return [
      icon,
      e(
        "div",
        {},
        {
          styles_: [
            vboxStyle,
            s("account_text", {
              "": (s) => {
                s.flexGrow = "1";
                s.minWidth = "0";
              },
            }),
          ],
          children_: [
            e(
              "div",
              { textContent: args.name },
              {
                styles_: [
                  s("account_name", {
                    "": (s) => {
                      s.fontWeight = "500";
                      s.overflow = "hidden";
                      s.textOverflow = "ellipsis";
                      s.whiteSpace = "nowrap";
                    },
                  }),
                ],
              },
            ),
            e(
              "div",
              { textContent: args.detail },
              {
                styles_: [
                  s("account_detail", {
                    "": (s) => {
                      s.color = varCForegroundMuted;
                      s.fontSize = "9.5pt";
                      s.overflow = "hidden";
                      s.textOverflow = "ellipsis";
                      s.whiteSpace = "nowrap";
                    },
                  }),
                ],
              },
            ),
          ],
        },
      ),
    ];
  };
  const accountRowStyle = s("account_row", {
    "": (s) => {
      s.padding = `calc(${varSPad} * 0.6) calc(${varSPad} * 0.8)`;
      s.gap = `calc(${varSGap} * 1.5)`;
      s.width = "100%";
    },
  });

  presentation.leafAccountDisplay = (args) => ({
    root: e(
      "div",
      {},
      {
        styles_: [
          hboxStyle,
          accountRowStyle,
          s("account_display", {
            "": (s) => {
              s.border = `1px solid ${varCBorder}`;
              s.borderRadius = varSRadius;
              s.background = varCBackgroundRaised;
            },
          }),
        ],
        children_: accountInner(args),
      },
    ),
  });

  const accountButtonStyle = s("account_button", {
    "": (s) => {
      s.textAlign = "left";
    },
    ":hover": (s) => {
      s.background = varCBackgroundHover;
    },
    ":focus-visible": (s) => {
      s.outline = `2px solid ${varCAccent}`;
      s.outlineOffset = "-2px";
    },
  });
  const accountFadedStyle = s("account_faded", {
    "": (s) => {
      s.opacity = "0.55";
    },
    ":hover": (s) => {
      s.opacity = "1";
    },
    ":focus-visible": (s) => {
      s.opacity = "1";
    },
  });
  presentation.leafAccountButton = (args) => ({
    root: e(
      "button",
      {},
      {
        styles_: [
          hboxStyle,
          accountRowStyle,
          accountButtonStyle,
          ...(args.faded ? [accountFadedStyle] : []),
        ],
        children_: accountInner(args),
      },
    ),
  });

  presentation.leafSuggestionButton = (args) => ({
    root: e(
      "button",
      { title: "Opens the provider in a new tab" },
      {
        styles_: [hboxStyle, accountRowStyle, accountButtonStyle, accountFadedStyle],
        children_: [
          e(
            "div",
            {},
            {
              styles_: [
                s("suggestion_icon", {
                  "": (s) => {
                    s.width = varSIcon;
                    s.height = varSIcon;
                    s.borderRadius = varSRadius;
                    s.border = `1px dashed ${varCBorder}`;
                    s.color = varCForegroundMuted;
                    s.display = "flex";
                    s.alignItems = "center";
                    s.justifyContent = "center";
                    s.fontSize = "16pt";
                  },
                }),
              ],
              children_: [icon(hoomIcons.personAdd)],
            },
          ),
          ...accountInner({ name: args.name, detail: args.detail }).slice(1),
        ],
      },
    ),
  });

  presentation.contAccountRow = (args) => {
    const del = e(
      "button",
      { title: "Remove", ariaLabel: "Remove" },
      { styles_: [menuButtonStyle], children_: [icon(hoomIcons.close)] },
    );
    return {
      root: e(
        "div",
        {},
        {
          styles_: [hboxStyle, accountRowStyle],
          children_: [...accountInner(args), del],
        },
      ),
      delete: del,
    };
  };

  window.hoomPresentation = presentation;

  addEventListener("DOMContentLoaded", (_) => {
    const resetStyle = e(
      "link",
      { rel: "stylesheet", href: new URL("style_reset.css", scriptUrl).href },
      {},
    );
    document.head.appendChild(resetStyle);
    notnull(document.body).classList.add(
      s("body", {
        "": (s) => {
          s.fontFamily = "system-ui, sans-serif";
          s.fontSize = "11pt";
          s.background = varCBackground;
          s.color = varCForeground;
        },
      }),
    );
  });
}
