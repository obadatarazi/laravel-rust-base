use serde::Serialize;

use crate::constant::SerializedGroup;

/// A JSON shape for model `M`, AromaCare's `JsonResource` subclasses.
///
/// Implement `make` and return `None` (skipped in JSON) for fields the group should not show,
/// which is what AromaCare's `$this->when($serializedGroup === ...)` does.
pub trait ApiResource<M>: Serialize + Sized {
    fn make(model: &M, group: SerializedGroup) -> Self;

    fn collection(models: &[M], group: SerializedGroup) -> Vec<Self> {
        models.iter().map(|model| Self::make(model, group)).collect()
    }
}
