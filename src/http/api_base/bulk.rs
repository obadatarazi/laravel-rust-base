use serde::Serialize;

/// The outcome of a bulk delete, the same keys AromaCare's `BaseService::bulkDelete` returns.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkDeleteResult {
    pub deleted_count: u64,
    pub deleted_ids: Vec<i64>,
    pub not_found_ids: Vec<i64>,
}

impl BulkDeleteResult {
    pub fn new(requested: &[i64], deleted: Vec<i64>) -> Self {
        let not_found_ids = requested.iter().copied().filter(|id| !deleted.contains(id)).collect();

        Self {
            deleted_count: deleted.len() as u64,
            deleted_ids: deleted,
            not_found_ids,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_ids_that_were_not_found() {
        let result = BulkDeleteResult::new(&[1, 2, 3], vec![1, 3]);

        assert_eq!(result.deleted_count, 2);
        assert_eq!(result.not_found_ids, [2]);
    }
}
