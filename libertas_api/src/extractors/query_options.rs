use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use libertas_core::{
    error::CoreError,
    schema::{
        FilterParams, ListMediaOptions, MetadataFilter, PaginationParams, SortOrder, SortParams,
    },
};

use crate::{error::ApiError, schema::ListMediaParams, state::AppState};

pub struct ApiListMediaOptions(pub ListMediaOptions);

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_LIMIT: u32 = 50;

impl From<ListMediaParams> for ListMediaOptions {
    fn from(params: ListMediaParams) -> Self {
        let sort = params.sort_by.map(|field| {
            let order = match params.order.as_deref() {
                Some("asc") => SortOrder::Asc,
                _ => SortOrder::Desc,
            };
            SortParams {
                sort_by: field,
                sort_order: order,
            }
        });

        let metadata_filters = if params.metadata.is_empty() {
            None
        } else {
            Some(
                params
                    .metadata
                    .into_iter()
                    .filter_map(|s| {
                        s.split_once(":").map(|(key, value)| MetadataFilter {
                            tag_name: key.to_string(),
                            tag_value: value.to_string(),
                        })
                    })
                    .collect::<Vec<_>>(),
            )
        };

        let pagination = {
            let page = params.page.unwrap_or(DEFAULT_PAGE);
            let limit = params.limit.unwrap_or(DEFAULT_LIMIT);

            let page = if page == 0 { DEFAULT_PAGE } else { page };

            let limit = if limit > (DEFAULT_LIMIT * 2) {
                DEFAULT_LIMIT * 2
            } else {
                limit
            };

            Some(PaginationParams { page, limit })
        };

        let filter = Some(FilterParams {
            mime_type: params.mime_type,
            metadata_filters,
        });

        ListMediaOptions {
            sort,
            filter,
            pagination,
        }
    }
}

impl FromRequestParts<AppState> for ApiListMediaOptions {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Query(params) = Query::<ListMediaParams>::from_request_parts(parts, state)
            .await
            .map_err(|e| ApiError::from(CoreError::Validation(e.to_string())))?;

        Ok(ApiListMediaOptions(params.into()))
    }
}
