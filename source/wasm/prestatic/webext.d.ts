declare namespace browser {
  namespace runtime {
    function getURL(path: string): string;
    const onMessage: {
      addListener(
        cb: (
          msg: any,
          sender: any,
          sendResponse: (r: any) => void,
        ) => boolean | undefined,
      ): void;
    };
  }
  namespace i18n {
    function getMessage(key: MessageKey, subs?: string[]): string;
  }
}
declare var chrome: typeof browser;
declare function importScripts(...urls: string[]): void;
declare function hoom_background(init: { module_or_path: string }): Promise<unknown>;
declare namespace hoom_background {
  function on_message(req: unknown, sender: unknown, sendResponse: (r: unknown) => void): void;
}
declare function hoom_content(init: { module_or_path: BufferSource }): Promise<unknown>;
declare const hoomContentWasmBase64: string;
