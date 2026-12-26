pub mod admin;
pub mod attached;
pub mod bitmap;
pub mod bitslice_postings;
pub mod builder;
pub mod buckets;
pub mod catalog;
pub mod compaction;
pub mod delta_mutation;
pub mod delta_postings;
pub mod dense_postings;
pub mod dictionary;
mod dictionary_build;
pub mod engine;
pub mod exact;
pub mod external;
pub mod flat_postings;
pub mod hierarchy;
pub mod import;
pub mod ingest;
pub mod intersect;
pub mod key;
pub mod logical;
pub mod maintenance;
pub mod manifest;
pub mod mutation;
pub mod operations;
pub mod overlay;
pub mod parquet_import;
pub mod parquet_payload;
pub mod planner;
pub mod postings;
pub mod query_api;
pub mod recovery;
pub mod rowids;
pub mod schema;
pub mod segmented_import;
pub mod segment;
pub mod service;
pub mod snapshot;
pub mod storage;
mod stream_builder;
pub mod telemetry;
pub mod versioned;

pub use admin::{
    add_index, dataset_stats, drop_index, list_indexes, rebuild_index, ColumnStats,
    DatasetStatsReport, IndexChangeReport, IndexInfo,
};
pub use bitmap::BitmapHierarchy;
pub use bitslice_postings::BitSlicePostingHierarchy;
pub use builder::{
    build_hybrid_u32_batches, build_u32_batches, build_u8_batches, BuildConfig, HierarchySpec,
};
pub use buckets::{
    bucket_root, combine_buckets, create_bucket, delete_bucket, list_buckets, rename_bucket,
    require_bucket_root, transfer_rows, validate_bucket_id, BucketCombineReport, BucketInfo,
    BucketTransferReport, DEFAULT_BUCKET,
};
pub use catalog::{
    abandon_generation, begin_generation, list_generations, publish_generation,
    publish_presealed_generation, resolve_dataset_root, rollback_generation,
    vacuum_generations, GenerationInfo, StagedGeneration, VacuumReport,
};
pub use compaction::{compact_dataset, CompactionConfig, CompactionReport};
pub use delta_mutation::{
    append_csv_delta, append_csv_delta_with_progress, apply_mutations_delta, CsvAppendReport,
};
pub use delta_postings::DeltaPostingHierarchy;
pub use dense_postings::DensePostingHierarchy;
pub use dictionary::{write_dictionary_record, DecodedValue, Dictionary};
pub use engine::{Engine, Predicate, QueryExplain, QueryPlanIndex, QueryStats};
pub use exact::add_exact_hierarchies;
pub use flat_postings::FlatPostingHierarchy;
pub use hierarchy::{Hierarchy, Record};
pub use import::{
    import_csv, import_csv_initial_with_progress, import_csv_with_progress, CsvImportConfig,
    CsvImportProgress, CsvImportReport, CsvImportStage,
};
pub use ingest::{import_external, ExternalFormat, ExternalImportConfig, ExternalImportReport};
pub use intersect::intersect_sorted;
pub use key::mixed_radix_key;
pub use logical::{
    dictionary_filename, LogicalDataset, LogicalExplain, LogicalPredicate, LogicalQueryResult,
    LogicalRow, NamedValue,
};
pub use maintenance::restore_backup;
pub use manifest::{ensure_supported_format, HierarchyMeta, Manifest, SegmentMeta, DATASET_FORMAT};
pub use mutation::{apply_mutations, Mutation, MutationConfig, MutationReport};
pub use operations::{
    backup_dataset, dataset_status, install_integrity_manifest, integrity_entry_for_file,
    read_integrity_manifest, seal_dataset, verify_dataset, verify_dataset_structure,
    verify_integrity_metadata, DatasetStatus, IntegrityEntry, IntegrityManifest,
    VerificationReport,
};
pub use overlay::{
    delta_path, read_overlay, write_overlay, write_visibility, DeltaLayerMeta, OverlayCatalog,
    VisibilityMap, VisibilityTarget, DELTAS_DIR, OVERLAY_FILE, VISIBILITY_FILE,
};
pub use parquet_import::{
    import_parquet_shards_initial, ParquetImportConfig, ParquetImportReport,
};
pub use parquet_payload::{read_token_projection, ParquetTokenWriter};
pub use planner::choose_hierarchies;
pub use postings::PostingHierarchy;
pub use query_api::{execute_query, QueryApiRow, QueryApiStats, QueryFilter, QueryRequest, QueryResponse};
pub use recovery::{recover_catalog, verify_versioned_dataset, RecoveryReport};
pub use rowids::{RowIdMap, RowIdWriter, ROW_IDS_FILE};
pub use schema::{
    read_schema, read_schema_file, write_schema, ColumnSchema, DatasetSchema, LogicalType,
    Normalization, SCHEMA_FORMAT,
};
pub use segmented_import::{
    append_csv_segmented_with_progress, import_csv_segmented_initial_with_progress,
    segmented_import_disk_floor, SegmentedCsvAppendReport, SegmentedCsvImportConfig,
    SegmentedCsvImportReport, DEFAULT_SEGMENTED_DICTIONARY_RUN_BYTES,
    DEFAULT_SEGMENTED_PART_BYTES, DEFAULT_SEGMENTED_PART_ROWS,
};
pub use segment::Segment;
pub use service::{serve, ServiceApiKey, ServiceConfig, ServiceRole};
pub use snapshot::{
    leased_generation_ids, vacuum_with_reader_leases, SafeVacuumReport, SnapshotLease,
};
pub use storage::{
    read_storage_layout, write_storage_layout, ParquetPayloadFile, StorageLayout, StorageMode,
    STORAGE_LAYOUT_FILE, STORAGE_LAYOUT_FORMAT,
};
pub use telemetry::{
    append_query_event, load_query_events, planner_indexes_for_request, query_event, record_query,
    workload_report, IndexRecommendation, IndexUseStats, QueryShapeStats, QueryTelemetryEvent,
    WorkloadReport,
};
pub use versioned::VersionedDataset;
