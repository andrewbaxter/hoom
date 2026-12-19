use {
    crate::StartRequest,
    schemars::JsonSchema,
    serde::{
        Deserialize,
        Serialize,
    },
};

glove::reqresp!(pub content_ipc {
    ScanPage(ScanPage) => PageScan,
    StartLogin(StartLogin) => StartLoginResp,
});

glove::reqresp!(pub background_ipc {
    PageDescription(PageDescription) =>(),
});

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct KnownProviderAccountPage {
    pub account_id_meta: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LoginPage {
    pub login_meta: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PageDescription {
    pub page_kind: PageKind,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PageKind {
    KnownProviderAccount,
    Login,
    ProviderAccount,
    Unmarked,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PageScan {
    pub page: ScannedPage,
    pub url: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProviderAccountPage {
    pub base_url: String,
    pub icon_link_href: Option<String>,
    pub provider_account_meta: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ScannedPage {
    KnownProviderAccount(KnownProviderAccountPage),
    Login(LoginPage),
    ProviderAccount(ProviderAccountPage),
    Unmarked,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScanPage {}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StartLogin {
    pub body: StartRequest,
    pub start_url: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StartLoginResp {
    pub body: String,
    pub status: u16,
}
