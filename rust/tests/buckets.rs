use lhr::{
    bucket_root, combine_buckets, create_bucket, dataset_stats, import_csv, list_buckets,
    rename_bucket, transfer_rows, ColumnSchema, CsvImportConfig, DatasetSchema, LogicalType,
    MutationConfig, Normalization,
};
use std::fs;

fn schema() -> DatasetSchema {
    DatasetSchema::new(vec![
        ColumnSchema {
            name: "email".into(),
            logical_type: LogicalType::Text,
            nullable: false,
            normalization: Normalization::TrimLowercase,
            null_values: vec![],
        },
        ColumnSchema {
            name: "country".into(),
            logical_type: LogicalType::Text,
            nullable: false,
            normalization: Normalization::TrimLowercase,
            null_values: vec![],
        },
    ])
    .unwrap()
}

fn import_config() -> CsvImportConfig {
    CsvImportConfig {
        page_rows: 16,
        batch_rows: 32,
        max_sort_records: 128,
        dictionary_run_bytes: 4096,
        accelerators: vec![],
    }
}

fn mutation_config() -> MutationConfig {
    MutationConfig {
        batch_rows: 16,
        max_sort_records: 128,
        dictionary_run_bytes: 4096,
    }
}

#[test]
fn attached_parquet_bucket_reports_manifest_facts() {
    let root = tempfile::tempdir().unwrap();
    create_bucket(root.path(), "apollo-full-50m", "Apollo full 50M").unwrap();
    let manifest = serde_json::json!({
        "format": "LHR-ATTACHED-PARQUET/1",
        "row_count": 50_761_482_u64,
        "columns": 114_usize,
        "source_bytes": 27_400_000_000_u64,
        "files": [],
    });
    fs::write(
        bucket_root(root.path(), "apollo-full-50m").unwrap().join(".parquet_attachment.json"),
        manifest.to_string(),
    )
    .unwrap();

    let bucket = list_buckets(root.path())
        .unwrap()
        .into_iter()
        .find(|bucket| bucket.id == "apollo-full-50m")
        .unwrap();
    assert!(bucket.ready);
    assert_eq!(bucket.rows, 50_761_482);
    assert_eq!(bucket.columns, 114);
    assert_eq!(bucket.total_bytes, 27_400_000_000);

    // An unsupported attachment format must not mark the bucket ready.
    let stale = serde_json::json!({
        "format": "LHR-ATTACHED-PARQUET/0",
        "row_count": 1_u64,
        "columns": 1_usize,
        "source_bytes": 1_u64,
        "files": [],
    });
    fs::write(
        bucket_root(root.path(), "apollo-full-50m").unwrap().join(".parquet_attachment.json"),
        stale.to_string(),
    )
    .unwrap();
    let bucket = list_buckets(root.path())
        .unwrap()
        .into_iter()
        .find(|bucket| bucket.id == "apollo-full-50m")
        .unwrap();
    assert!(!bucket.ready);
    assert_eq!(bucket.rows, 0);
}

#[test]
fn legacy_default_and_named_bucket_workflows_are_compatible() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("default.csv");
    fs::write(
        &source,
        "email,country\na@example.com,pk\nb@example.com,us\n",
    )
    .unwrap();
    import_csv(root.path(), &source, &schema(), &import_config()).unwrap();

    let initial = list_buckets(root.path()).unwrap();
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0].id, "default");
    assert!(initial[0].ready);
    assert_eq!(initial[0].rows, 2);

    let renamed = rename_bucket(root.path(), "default", "Shopify master").unwrap();
    assert_eq!(renamed.name, "Shopify master");
    assert_eq!(list_buckets(root.path()).unwrap()[0].name, "Shopify master");

    create_bucket(root.path(), "qualified", "Qualified").unwrap();
    let qualified_root = bucket_root(root.path(), "qualified").unwrap();
    assert!(!list_buckets(root.path())
        .unwrap()
        .into_iter()
        .find(|bucket| bucket.id == "qualified")
        .unwrap()
        .ready);

    let copy = transfer_rows(
        root.path(),
        "default",
        "qualified",
        &[0],
        false,
        &mutation_config(),
    )
    .unwrap();
    assert_eq!(copy.rows_requested, 1);
    assert_eq!(copy.destination_report.rows_before, 0);
    assert_eq!(copy.destination_report.rows_after, 1);
    assert_eq!(dataset_stats(&qualified_root).unwrap().rows, 1);
    assert_eq!(dataset_stats(root.path()).unwrap().rows, 2);

    let moved = transfer_rows(
        root.path(),
        "default",
        "qualified",
        &[1],
        true,
        &mutation_config(),
    )
    .unwrap();
    assert!(moved.warning.is_none());
    assert_eq!(dataset_stats(root.path()).unwrap().rows, 1);
    assert_eq!(dataset_stats(&qualified_root).unwrap().rows, 2);

    let combined = combine_buckets(
        root.path(),
        &["default".into(), "qualified".into()],
        "combined",
        "Combined",
        &import_config(),
    )
    .unwrap();
    assert_eq!(combined.rows, 3);
    assert_eq!(dataset_stats(bucket_root(root.path(), "combined").unwrap()).unwrap().rows, 3);
}

