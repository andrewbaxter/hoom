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
  namespace webNavigation {
    const onCommitted: { addListener(cb: (details: unknown) => void): void };
    const onErrorOccurred: { addListener(cb: (details: unknown) => void): void };
  }
  const webRequest:
    | {
        onBeforeRequest: {
          addListener(cb: (details: unknown) => void, filter: { urls: string[]; types: string[] }): void;
        };
      }
    | undefined;
  namespace tabs {
    const onRemoved: { addListener(cb: (tabId: number) => void): void };
  }
  namespace alarms {
    const onAlarm: { addListener(cb: (alarm: unknown) => void): void };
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
  function on_main_frame_request(details: unknown): void;
  function on_navigation_error(details: unknown): void;
  function on_tab_removed(tabId: number): void;
  function on_alarm(alarm: unknown): void;
}
declare function hoom_content(init: { module_or_path: BufferSource }): Promise<unknown>;
declare const hoomContentWasmBase64: string;
