pub mod games;
pub mod rooms;
pub mod ws;

// `ApiError`/`ApiResult` live in the shared core; re-export under `routes`
// so existing `crate::routes::error::…` paths keep resolving.
pub use crate::core::error;
