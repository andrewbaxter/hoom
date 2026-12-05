declare type Presentation = {
    classStateHidden: (args: {  }) => { value: string };
    classStateThinking: (args: {  }) => { value: string };
    contRoot: (args: { popup: boolean, children: HTMLElement[] }) => { root: HTMLElement };
    contPage: (args: { title: string, menu: HTMLElement[], children: HTMLElement[] }) => { root: HTMLElement };
    contSection: (args: { title: string, children: HTMLElement[] }) => { root: HTMLElement };
    contList: (args: { children: HTMLElement[] }) => { root: HTMLElement };
    contButtonRow: (args: { children: HTMLElement[] }) => { root: HTMLElement };
    leafAsyncBlock: (args: {  }) => { root: HTMLElement };
    leafErrBlock: (args: { data: string }) => { root: HTMLElement };
    leafText: (args: { text: string }) => { root: HTMLElement };
    leafNotice: (args: { text: string }) => { root: HTMLElement };
    leafButton: (args: { text: string, primary: boolean }) => { root: HTMLElement };
    leafInput: (args: { placeholder: string, value: string }) => { root: HTMLElement };
    leafSelect: (args: { options: string[] }) => { root: HTMLElement };
    leafLink: (args: { text: string, link: string }) => { root: HTMLElement };
    leafMenuButtonManage: (args: {  }) => { root: HTMLElement };
    leafAccountDisplay: (args: { icon?: string, name: string, detail: string }) => { root: HTMLElement };
    leafAccountButton: (args: { icon?: string, name: string, detail: string, faded: boolean }) => { root: HTMLElement };
    leafSuggestionButton: (args: { name: string, detail: string }) => { root: HTMLElement };
    contAccountRow: (args: { icon?: string, name: string, detail: string }) => { root: HTMLElement, delete: HTMLElement };
};
declare const hoomIcons: {
    settings: string;
    close: string;
    personAdd: string;
};
