//! Compliance review API.

use crate::{
    api::resource::{route, Resource},
    client::Client,
    error::Result,
    models::compliance::{
        ReviewCase, ReviewCaseListParams, ReviewCaseRespondRequest, ReviewItem, ReviewNotice,
        ReviewNoticeListParams,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for compliance review (`/v1/compliance/review`).
///
/// It uses the client's Admin API key, which needs the
/// `read:compliance_review_cases` scope, and `write:compliance_review_cases`
/// to respond to a case. [`get_item`](Self::get_item) takes another credential.
#[derive(Clone)]
pub struct ComplianceReviewApi {
    resource: Resource,
}

impl ComplianceReviewApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Get a case.
    pub async fn get_case(
        &self,
        case_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ReviewCase> {
        let path = route("/compliance/review/cases/{}", &[case_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List cases, one page at a time.
    pub async fn list_cases(
        &self,
        params: Option<ReviewCaseListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ReviewCase>> {
        self.resource
            .list("/compliance/review/cases", params.as_ref(), options)
            .await
    }

    /// Walk every page of cases, within the given limits.
    pub fn case_pages(
        &self,
        params: ReviewCaseListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ReviewCase>> {
        let path = "/compliance/review/cases".to_owned();
        self.resource.pages(path, params, limits, options)
    }

    /// Respond to a case, which closes it for good. Only the first response
    /// counts, so the same request can safely be sent again.
    pub async fn respond_to_case(
        &self,
        case_id: &str,
        request: ReviewCaseRespondRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReviewCase> {
        let path = route("/compliance/review/cases/{}/respond", &[case_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get a flagged message or other item that a case lists.
    ///
    /// Set the client's Admin API key to a Compliance Access Key with the
    /// `read:compliance_review_items` scope. A message that was recorded with a
    /// user profile also needs an `anthropic-user-profile-id` header with the
    /// profile's ID, set in `options`.
    pub async fn get_item(
        &self,
        item_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ReviewItem> {
        let path = route("/compliance/review/items/{}", &[item_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List Anthropic's notices, one page at a time.
    pub async fn list_notices(
        &self,
        params: Option<ReviewNoticeListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ReviewNotice>> {
        self.resource
            .list("/compliance/review/notices", params.as_ref(), options)
            .await
    }

    /// Walk every page of notices, within the given limits.
    pub fn notice_pages(
        &self,
        params: ReviewNoticeListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ReviewNotice>> {
        let path = "/compliance/review/notices".to_owned();
        self.resource.pages(path, params, limits, options)
    }
}
