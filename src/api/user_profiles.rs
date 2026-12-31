//! User Profiles API.

use crate::{
    api::resource::{add_betas, route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::user_profile::{
        ActionUrl, ActionUrlCreateRequest, DeletedUserProfile, EligibilityList,
        EligibilityListListParams, EnrollmentUrl, GoogleDataControls,
        GoogleDataControlsUpdateRequest, UserProfile, UserProfileCreateRequest,
        UserProfileListParams, UserProfileUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
    utils::http::error_for_status,
};

/// Add the header that a request with policy attestations needs.
fn attestation_options(attests: bool, options: Option<RequestOptions>) -> Option<RequestOptions> {
    if attests {
        add_betas(options, &[beta_headers::EFS_ATTESTATION])
    } else {
        options
    }
}

/// API client for user profiles (`/v1/user_profiles`).
#[derive(Clone)]
pub struct UserProfilesApi {
    resource: Resource,
}

impl UserProfilesApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[]),
        }
    }

    /// The published eligibility lists. Only for platforms that Anthropic has
    /// approved.
    pub fn eligibility_lists(&self) -> EligibilityListsApi {
        EligibilityListsApi::new(self.resource.client().clone())
    }

    /// A profile's keys and buckets for Claude on Google Cloud.
    pub fn google_data_controls(&self, profile_id: impl Into<String>) -> GoogleDataControlsApi {
        GoogleDataControlsApi::new(self.resource.client().clone(), profile_id)
    }

    /// Create a user profile.
    pub async fn create(
        &self,
        request: UserProfileCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<UserProfile> {
        let options = attestation_options(request.policy_attestations.is_some(), options);
        self.resource
            .send(HttpMethod::Post, "/user_profiles", &request, options)
            .await
    }

    /// Get a user profile.
    pub async fn get(
        &self,
        profile_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<UserProfile> {
        let path = route("/user_profiles/{}", &[profile_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a user profile. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        profile_id: &str,
        request: UserProfileUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<UserProfile> {
        let path = route("/user_profiles/{}", &[profile_id])?;
        let options = attestation_options(request.policy_attestations.is_some(), options);
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List user profiles, one page at a time.
    pub async fn list(
        &self,
        params: Option<UserProfileListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<UserProfile>> {
        self.resource
            .list("/user_profiles", params.as_ref(), options)
            .await
    }

    /// Walk every page of user profiles, within the given limits.
    pub fn pages(
        &self,
        params: UserProfileListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<UserProfile>> {
        self.resource
            .pages("/user_profiles".to_owned(), params, limits, options)
    }

    /// Delete a user profile. Stop sending its ID with requests first.
    pub async fn delete(
        &self,
        profile_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedUserProfile> {
        let path = route("/user_profiles/{}", &[profile_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Create a link for the person who takes an action on a profile, such as
    /// enrolling in a program.
    pub async fn create_action_url(
        &self,
        profile_id: &str,
        request: ActionUrlCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ActionUrl> {
        let path = route("/user_profiles/{}/action_urls", &[profile_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Create an enrollment link on Claude Platform on AWS. On the Claude API,
    /// use [`create_action_url`](Self::create_action_url).
    pub async fn create_enrollment_url(
        &self,
        profile_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<EnrollmentUrl> {
        let path = route("/user_profiles/{}/enrollment_url", &[profile_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

/// API client for eligibility lists (`/v1/user_profiles/eligibility_lists`).
#[derive(Clone)]
pub struct EligibilityListsApi {
    resource: Resource,
}

impl EligibilityListsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::EFS_ATTESTATION]),
        }
    }

    /// Get one version of a list.
    pub async fn get(
        &self,
        eligibility_list_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<EligibilityList> {
        let path = route(
            "/user_profiles/eligibility_lists/{}",
            &[eligibility_list_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List the versions of a policy's list, newest first, one page at a time.
    pub async fn list(
        &self,
        params: EligibilityListListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<EligibilityList>> {
        self.resource
            .list("/user_profiles/eligibility_lists", Some(&params), options)
            .await
    }

    /// Walk every page of a policy's versions, within the given limits.
    pub fn pages(
        &self,
        params: EligibilityListListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<EligibilityList>> {
        let path = "/user_profiles/eligibility_lists".to_owned();
        self.resource.pages(path, params, limits, options)
    }

    /// Download the file of one version. The request is sent once.
    ///
    /// Compare its length and SHA-256 with the version's
    /// [`file`](EligibilityList::file) before you use it.
    pub async fn download(
        &self,
        eligibility_list_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<u8>> {
        let path = route(
            "/user_profiles/eligibility_lists/{}/content",
            &[eligibility_list_id],
        )?;
        let options = self.resource.options(options);
        let client = self.resource.client();
        let response = client
            .request_stream(HttpMethod::Get, &path, None, options)
            .await?;
        Ok(error_for_status(response).await?.bytes().await?.to_vec())
    }
}

/// API client for a profile's Google-managed data controls
/// (`/v1/user_profiles/{user_profile_id}/providers/google/data_controls`).
#[derive(Clone)]
pub struct GoogleDataControlsApi {
    resource: Resource,
    profile_id: String,
}

impl GoogleDataControlsApi {
    /// Create a client for the profile with the given ID.
    pub fn new(client: Client, profile_id: impl Into<String>) -> Self {
        let betas = &[
            beta_headers::USER_PROFILES_2026_09,
            beta_headers::GOOGLE_DATA_CONTROLS,
        ];
        Self {
            resource: Resource::workspace(client, betas),
            profile_id: profile_id.into(),
        }
    }

    /// Get the profile's keys and buckets, with each region's state.
    pub async fn get(&self, options: Option<RequestOptions>) -> Result<GoogleDataControls> {
        let path = self.path()?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Change the profile's keys or buckets. Controls and regions left out of
    /// the request stay as they are.
    pub async fn update(
        &self,
        request: GoogleDataControlsUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<GoogleDataControls> {
        let path = self.path()?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    fn path(&self) -> Result<String> {
        route(
            "/user_profiles/{}/providers/google/data_controls",
            &[&self.profile_id],
        )
    }
}
