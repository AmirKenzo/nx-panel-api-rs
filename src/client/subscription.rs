use super::*;

/// Subscription routes take a user's `sub_url`, which may live on another domain than the
/// panel. They never send the API token.
impl NxClient {
    async fn subscription(&self, sub_url: &str, segments: &[&str]) -> NxResult<Response> {
        let base = Url::parse(sub_url).map_err(|err| NxError::InvalidUrl(err.to_string()))?;
        let url = join(&base, segments, &Query::new())?;
        let path = [&["/sub/***"], segments].concat().join("/");
        self.execute(Method::GET, url, path, HeaderMap::new(), None)
            .await
    }

    /// The subscription body, in the format the panel picks for this client's user agent.
    ///
    /// `GET /sub/{token}`
    pub async fn get_subscription(&self, sub_url: &str) -> NxResult<String> {
        self.subscription(sub_url, &[]).await.map(Response::text)
    }

    /// The subscription page as HTML.
    ///
    /// `GET /sub/{token}/page`
    pub async fn get_subscription_page(&self, sub_url: &str) -> NxResult<String> {
        self.subscription(sub_url, &["page"])
            .await
            .map(Response::text)
    }

    /// What the subscription page shows: usage, expiry and configs.
    ///
    /// `GET /sub/{token}/info`
    pub async fn get_subscription_info(&self, sub_url: &str) -> NxResult<SubscriptionInfo> {
        self.subscription(sub_url, &["info"]).await?.decode()
    }

    /// A file of the subscription page's theme.
    ///
    /// `GET /sub/{token}/_assets/{path}`
    pub async fn get_subscription_asset(&self, sub_url: &str, path: &str) -> NxResult<Vec<u8>> {
        let mut segments = vec!["_assets"];
        segments.extend(path.split('/').filter(|part| !part.is_empty()));
        self.subscription(sub_url, &segments)
            .await
            .map(|response| response.body)
    }
}
