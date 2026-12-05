declare namespace browser {
  namespace runtime {
    function sendMessage(msg: any): Promise<any>;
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
  namespace action {
    function setBadgeText(args: { tabId: number; text: string }): Promise<void>;
    function setBadgeBackgroundColor(args: {
      tabId: number;
      color: string;
    }): Promise<void>;
  }
}
declare var chrome: typeof browser;
