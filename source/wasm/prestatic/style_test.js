{
  const presentation = window.hoomPresentation;
  addEventListener("DOMContentLoaded", (_) => {
    const icon =
      "data:image/svg+xml," +
      encodeURIComponent(
        `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="#4a8"/></svg>`,
      );

    const shortText = "A short notice.";
    const longText =
      "A longer notice that wraps onto several lines, to check line height and spacing against the elements around it. ".repeat(2);
    const longName =
      "a.very.long.account.name.that.does.not.fit.in.the.popup@subdomain.example.com";
    const longDetail =
      "https://a.very.long.provider.origin.example.com.that.does.not.fit";
    const longError = `Error text: ${"something went wrong; ".repeat(12)}`;

    /** @type {(text: string) => HTMLElement} */
    const notice = (text) => presentation.leafNotice({ text: text }).root;

    /** @type {(text: string) => HTMLElement} */
    const err = (text) => presentation.leafErrBlock({ data: text }).root;

    /** @type {(title: string, children: HTMLElement[]) => HTMLElement} */
    const section = (title, children) =>
      presentation.contSection({ title: title, children: children }).root;

    /** @type {(children: HTMLElement[]) => HTMLElement} */
    const list = (children) => presentation.contList({ children: children }).root;

    /** @type {(text: string, primary: boolean) => HTMLElement} */
    const button = (text, primary) =>
      presentation.leafButton({ text: text, primary: primary }).root;

    /** @type {(children: HTMLElement[]) => HTMLElement} */
    const buttonRow = (children) =>
      presentation.contButtonRow({ children: children }).root;

    /** @type {(popup: boolean, children: HTMLElement[]) => HTMLElement} */
    const view = (popup, children) =>
      presentation.contRoot({
        popup: popup,
        children: [presentation.contViewBody({ children: children }).root],
      }).root;

    /** @type {(icon: string | undefined, name: string, detail: string, faded: boolean) => HTMLElement} */
    const accountButton = (icon, name, detail, faded) =>
      presentation.leafAccountButton({
        icon: icon,
        name: name,
        detail: detail,
        faded: faded,
      }).root;

    /** @type {(name: string, detail: string) => HTMLElement} */
    const suggestion = (name, detail) =>
      presentation.leafSuggestionButton({ name: name, detail: detail }).root;

    /** @type {(icon: string | undefined, name: string, detail: string) => HTMLElement} */
    const accountRow = (icon, name, detail) =>
      presentation.contAccountRow({ icon: icon, name: name, detail: detail }).root;

    /** @type {(n: number) => [string | undefined, string, string][]} */
    const manyAccounts = (n) => {
      /** @type {[string | undefined, string, string][]} */
      const out = [
        [icon, "Alice", "https://accounts.example.com"],
        [undefined, "bob@other.example", "https://login.other.example"],
        [icon, longName, longDetail],
      ];
      for (let i = 0; out.length < n; i += 1) {
        out.push([
          i % 2 == 0 ? icon : undefined,
          `user${i}@idp${i}.example`,
          `https://idp${i}.example`,
        ]);
      }
      return out;
    };

    const thinkingButton = () => {
      const out = button("Thinking", true);
      out.classList.add(presentation.classStateThinking({}).value);
      return out;
    };

    /** @type { { [hash: string]: () => HTMLElement } } */
    const tests = {
      "#async-block": () => view(true, [presentation.leafAsyncBlock({}).root]),
      "#notice": () => view(true, [notice(shortText), notice(longText)]),
      "#err-block": () =>
        view(true, [err("Short error"), err(longError), err("Line one\nLine two")]),
      "#section": () =>
        view(true, [
          section("Section title", [
            notice(longText),
            buttonRow([button("Secondary", false), button("Primary", true)]),
          ]),
          section("Empty section", []),
        ]),
      "#buttons": () =>
        view(true, [
          buttonRow([button("Secondary", false), button("Primary", true), thinkingButton()]),
          buttonRow([
            button("A button with a long label", false),
            button("Another button with a long label", true),
          ]),
        ]),
      "#checkbox": () =>
        view(false, [
          presentation.leafCheckbox({ text: "Unchecked", checked: false }).root,
          presentation.leafCheckbox({ text: "Checked", checked: true }).root,
          presentation.leafCheckbox({ text: longText, checked: false }).root,
        ]),
      "#account-display": () =>
        view(true, [
          presentation.leafAccountDisplay({ icon: icon, name: "Alice", detail: "https://accounts.example.com" }).root,
          presentation.leafAccountDisplay({ name: "bob@other.example", detail: "https://login.other.example" }).root,
          presentation.leafAccountDisplay({ icon: icon, name: longName, detail: longDetail }).root,
        ]),
      "#account-buttons": () =>
        view(true, [
          list([
            accountButton(icon, "Alice", "https://accounts.example.com", false),
            accountButton(undefined, "bob@other.example", "https://login.other.example", false),
            accountButton(icon, "Faded", "https://accounts.example.com", true),
            accountButton(icon, longName, longDetail, false),
            suggestion("Suggestion", "https://idp.example.net"),
            suggestion(longName, longDetail),
          ]),
        ]),
      "#account-rows": () =>
        view(false, [
          list([
            accountRow(icon, "Alice", "https://accounts.example.com"),
            accountRow(undefined, "bob@other.example", "https://login.other.example"),
            accountRow(icon, longName, longDetail),
          ]),
        ]),
      "#popup-overflow": () =>
        view(true, [
          section("Section title", [
            presentation.leafAccountDisplay({ icon: icon, name: longName, detail: longDetail }).root,
            notice(longText),
            buttonRow([button("Primary", true)]),
          ]),
          section("Section title", [
            list([
              ...manyAccounts(14).map(([i, n, d], j) => accountButton(i, n, d, j >= 2)),
              suggestion("Suggestion", longDetail),
            ]),
            err(longError),
          ]),
        ]),
      "#options-overflow": () =>
        view(false, [
          section("Section title", [
            list(manyAccounts(40).map(([i, n, d]) => accountRow(i, n, d))),
          ]),
          section("Section title", [
            notice(longText),
            buttonRow([button("Primary", true)]),
          ]),
        ]),
    };
    addEventListener("hashchange", () => location.reload());
    const test = tests[location.hash];
    if (test != null) {
      document.body.append(test());
    } else {
      for (const hash of Object.keys(tests)) {
        const link = document.createElement("a");
        link.href = hash;
        link.textContent = hash;
        link.style.display = "block";
        link.style.textDecoration = "underline";
        document.body.appendChild(link);
      }
    }
  });
}
