use serde::Serialize;

/// Which shape a resource renders, like AromaCare's `SerializedGroup::List|Details`.
///
/// AromaCare stores the group on the request (`setSerializedGroup`) and every resource reads it
/// back. Here the handler passes it to the resource directly, so nothing hides in request state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SerializedGroup {
    List,
    Details,
}

impl SerializedGroup {
    pub fn is_details(self) -> bool {
        self == Self::Details
    }
}
