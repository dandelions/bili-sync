use std::collections::HashSet;
use std::sync::Arc;

use anyhow::{Context, Result};
use axum::extract::{Extension, Path, Query};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use bili_sync_entity::rule::Rule;
use bili_sync_entity::*;
use bili_sync_migration::Expr;
use futures::stream::FuturesUnordered;
use futures::{StreamExt, TryStreamExt};
use itertools::Itertools;
use sea_orm::ActiveValue::Set;
use sea_orm::entity::prelude::*;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QuerySelect, QueryTrait, TransactionTrait};

use crate::adapter::{_ActiveModel, VideoSource as _, VideoSourceEnum};
use crate::api::error::InnerApiError;
use crate::api::request::{
    DefaultPathRequest, FullSyncVideoSourceRequest, InsertCollectionRequest, InsertFavoriteRequest,
    InsertSubmissionRequest, NormalVideoDownloadMode, UpdateVideoSourceRequest,
};
use crate::api::response::{
    FullSyncVideoSourceResponse, UpdateVideoSourceResponse, VideoSource, VideoSourceDetail,
    VideoSourcesDetailsResponse, VideoSourcesResponse,
};
use crate::api::wrapper::{ApiError, ApiResponse, ValidatedJson};
use crate::bilibili::{BiliClient, Collection, CollectionItem, FavoriteList, Submission};
use crate::config::{PathSafeTemplate, TEMPLATE, VersionedConfig};
use crate::utils::model::reset_media_download_status;
use crate::utils::rule::FieldEvaluatable;

mod normal_video_api;
use normal_video_api::insert_normal_video;

pub(super) fn router() -> Router {
    Router::new()
        .route("/video-sources", get(get_video_sources))
        .route("/video-sources/details", get(get_video_sources_details))
        .route(
            "/video-sources/{type}/default-path",
            get(get_video_sources_default_path),
        ) // 仅用于前端获取默认路径
        .route(
            "/video-sources/{type}/{id}",
            put(update_video_source).delete(remove_video_source),
        )
        .route("/video-sources/{type}/{id}/evaluate", post(evaluate_video_source))
        .route("/video-sources/{type}/{id}/download", post(download_video_source))
        .route("/video-sources/{type}/{id}/download/pause", post(pause_video_source))
        .route("/video-sources/{type}/{id}/download/resume", post(resume_video_source))
        .route("/video-sources/{type}/{id}/full-sync", post(full_sync_video_source))
        .route("/video-sources/favorites", post(insert_favorite))
        .route("/video-sources/collections", post(insert_collection))
        .route("/video-sources/submissions", post(insert_submission))
        .route("/video-sources/normal_videos", post(insert_normal_video))
}

/// 列出所有视频来源
pub async fn get_video_sources(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<ApiResponse<VideoSourcesResponse>, ApiError> {
    let (collection, favorite, submission, mut watch_later, normal_videos) = tokio::try_join!(
        collection::Entity::find()
            .select_only()
            .columns([collection::Column::Id, collection::Column::Name])
            .into_model::<VideoSource>()
            .all(&db),
        favorite::Entity::find()
            .select_only()
            .columns([favorite::Column::Id, favorite::Column::Name])
            .into_model::<VideoSource>()
            .all(&db),
        submission::Entity::find()
            .select_only()
            .column(submission::Column::Id)
            .column_as(submission::Column::UpperName, "name")
            .into_model::<VideoSource>()
            .all(&db),
        watch_later::Entity::find()
            .select_only()
            .column(watch_later::Column::Id)
            .column_as(Expr::value("稍后再看"), "name")
            .into_model::<VideoSource>()
            .all(&db),
        normal_video::Entity::find()
            .select_only()
            .columns([normal_video::Column::Id, normal_video::Column::Name])
            .into_model::<VideoSource>()
            .all(&db)
    )?;
    // watch_later 是一个特殊的视频来源，如果不存在则添加一个默认项
    if watch_later.is_empty() {
        watch_later.push(VideoSource {
            id: 1,
            name: "稍后再看".to_string(),
        });
    }
    Ok(ApiResponse::ok(VideoSourcesResponse {
        collection,
        favorite,
        submission,
        watch_later,
        normal_videos,
    }))
}

/// 获取视频来源详情
pub async fn get_video_sources_details(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<ApiResponse<VideoSourcesDetailsResponse>, ApiError> {
    let (mut collections, mut favorites, mut submissions, mut watch_later, mut normal_videos) = tokio::try_join!(
        collection::Entity::find()
            .select_only()
            .columns([
                collection::Column::Id,
                collection::Column::Name,
                collection::Column::Path,
                collection::Column::AudioPath,
                collection::Column::Rule,
                collection::Column::FilterOption,
                collection::Column::VideoName,
                collection::Column::Enabled,
                collection::Column::LatestRowAt
            ])
            .into_model::<VideoSourceDetail>()
            .all(&db),
        favorite::Entity::find()
            .select_only()
            .columns([
                favorite::Column::Id,
                favorite::Column::Name,
                favorite::Column::Path,
                favorite::Column::AudioPath,
                favorite::Column::Rule,
                favorite::Column::FilterOption,
                favorite::Column::VideoName,
                favorite::Column::Enabled,
                favorite::Column::LatestRowAt
            ])
            .into_model::<VideoSourceDetail>()
            .all(&db),
        submission::Entity::find()
            .select_only()
            .column_as(submission::Column::UpperName, "name")
            .columns([
                submission::Column::Id,
                submission::Column::Path,
                submission::Column::AudioPath,
                submission::Column::Enabled,
                submission::Column::Rule,
                submission::Column::FilterOption,
                submission::Column::VideoName,
                submission::Column::UseDynamicApi,
                submission::Column::LatestRowAt
            ])
            .into_model::<VideoSourceDetail>()
            .all(&db),
        watch_later::Entity::find()
            .select_only()
            .column_as(Expr::value("稍后再看"), "name")
            .columns([
                watch_later::Column::Id,
                watch_later::Column::Path,
                watch_later::Column::AudioPath,
                watch_later::Column::Enabled,
                watch_later::Column::Rule,
                watch_later::Column::FilterOption,
                watch_later::Column::VideoName,
                watch_later::Column::LatestRowAt
            ])
            .into_model::<VideoSourceDetail>()
            .all(&db),
        normal_video::Entity::find()
            .select_only()
            .columns([
                normal_video::Column::Id,
                normal_video::Column::Name,
                normal_video::Column::Path,
                normal_video::Column::AudioPath,
                normal_video::Column::Rule,
                normal_video::Column::FilterOption,
                normal_video::Column::VideoName,
                normal_video::Column::Enabled,
                normal_video::Column::LatestRowAt,
            ])
            .into_model::<VideoSourceDetail>()
            .all(&db)
    )?;
    if watch_later.is_empty() {
        watch_later.push(VideoSourceDetail {
            id: 1,
            name: "稍后再看".to_string(),
            path: String::new(),
            audio_path: None,
            rule: None,
            filter_option: None,
            rule_display: None,
            video_name: None,
            use_dynamic_api: None,
            enabled: false,
            latest_row_at: None,
        })
    }
    for sources in [
        &mut collections,
        &mut favorites,
        &mut submissions,
        &mut watch_later,
        &mut normal_videos,
    ] {
        sources.iter_mut().for_each(|item| {
            if let Some(rule) = &item.rule {
                item.rule_display = Some(rule.to_string());
            }
            item.latest_row_at = item.latest_row_at.filter(|dt| dt.and_utc().timestamp() != 0);
        });
    }
    Ok(ApiResponse::ok(VideoSourcesDetailsResponse {
        collections,
        favorites,
        submissions,
        watch_later,
        normal_videos,
    }))
}

pub async fn get_video_sources_default_path(
    Path(source_type): Path<String>,
    Query(params): Query<DefaultPathRequest>,
) -> Result<ApiResponse<String>, ApiError> {
    let template_name = match source_type.as_str() {
        "favorites" => "favorite_default_path",
        "collections" => "collection_default_path",
        "submissions" => "submission_default_path",
        "normal_videos" | "normal_video" => "favorite_default_path",
        _ => return Err(InnerApiError::BadRequest("Invalid video source type".to_string()).into()),
    };
    let template = TEMPLATE.read();
    Ok(ApiResponse::ok(
        template.path_safe_render(template_name, &serde_json::to_value(params)?)?,
    ))
}

/// 更新视频来源
pub async fn update_video_source(
    Path((source_type, id)): Path<(String, i32)>,
    Extension(db): Extension<DatabaseConnection>,
    ValidatedJson(request): ValidatedJson<UpdateVideoSourceRequest>,
) -> Result<ApiResponse<UpdateVideoSourceResponse>, ApiError> {
    let rule_display = request.rule.as_ref().map(|rule| rule.to_string());
    let has_audio_path_field = request.audio_path.is_some();
    let has_custom_filter_option = request.filter_option.is_some();
    let use_global_filter_option = !has_custom_filter_option;
    let audio_path = request
        .audio_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            request
                .filter_option
                .as_ref()
                .and_then(|opt| opt.audio_path.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        });
    let filter_option = request
        .filter_option
        .map(|mut option| {
            if option.audio_only {
                option.save_audio = false;
                option.audio_path = None;
            } else if option.save_audio {
                option.audio_path = audio_path.clone().or_else(|| {
                    option
                        .audio_path
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                });
            } else {
                option.audio_path = None;
            }
            serde_json::to_value(option)
        })
        .transpose()?;
    let source_filter = match source_type.as_str() {
        "collections" => video::Column::CollectionId.eq(id),
        "favorites" => video::Column::FavoriteId.eq(id),
        "submissions" => video::Column::SubmissionId.eq(id),
        "watch_later" => video::Column::WatchLaterId.eq(id),
        "normal_videos" | "normal_video" => video::Column::NormalVideoId.eq(id),
        _ => return Err(InnerApiError::BadRequest("Invalid video source type".to_string()).into()),
    };
    let has_video_name_field = request.video_name.is_some();
    let video_name = request
        .video_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let should_reset_media = matches!(source_type.as_str(), "normal_videos" | "normal_video")
        || has_custom_filter_option
        || use_global_filter_option
        || has_video_name_field
        || has_audio_path_field;
    let active_model = match source_type.as_str() {
        "collections" => collection::Entity::find_by_id(id).one(&db).await?.map(|model| {
            let mut active_model: collection::ActiveModel = model.into();
            active_model.path = Set(request.path);
            active_model.audio_path = Set(audio_path.clone());
            active_model.enabled = Set(request.enabled);
            active_model.rule = Set(request.rule);
            active_model.filter_option = Set(filter_option);
            active_model.video_name = Set(video_name.clone());
            _ActiveModel::Collection(active_model)
        }),
        "favorites" => favorite::Entity::find_by_id(id).one(&db).await?.map(|model| {
            let mut active_model: favorite::ActiveModel = model.into();
            active_model.path = Set(request.path);
            active_model.audio_path = Set(audio_path.clone());
            active_model.enabled = Set(request.enabled);
            active_model.rule = Set(request.rule);
            active_model.filter_option = Set(filter_option);
            active_model.video_name = Set(video_name.clone());
            _ActiveModel::Favorite(active_model)
        }),
        "submissions" => submission::Entity::find_by_id(id).one(&db).await?.map(|model| {
            let mut active_model: submission::ActiveModel = model.into();
            active_model.path = Set(request.path.clone());
            active_model.audio_path = Set(audio_path.clone());
            active_model.enabled = Set(request.enabled);
            active_model.rule = Set(request.rule.clone());
            active_model.filter_option = Set(filter_option.clone());
            active_model.video_name = Set(video_name.clone());
            if let Some(use_dynamic_api) = request.use_dynamic_api {
                active_model.use_dynamic_api = Set(use_dynamic_api);
            }
            _ActiveModel::Submission(active_model)
        }),
        "normal_videos" | "normal_video" => normal_video::Entity::find_by_id(id).one(&db).await?.map(|model| {
            let mut active_model: normal_video::ActiveModel = model.into();
            active_model.path = Set(request.path.clone());
            active_model.audio_path = Set(audio_path.clone());
            active_model.enabled = Set(request.enabled);
            active_model.rule = Set(request.rule.clone());
            active_model.filter_option = Set(filter_option.clone());
            active_model.video_name = Set(video_name.clone());
            _ActiveModel::NormalVideo(active_model)
        }),
        "watch_later" => match watch_later::Entity::find_by_id(id).one(&db).await? {
            // 稍后再看需要做特殊处理，get 时如果稍后再看不存在返回的是 id 为 1 的假记录
            // 因此此处可能是更新也可能是插入，做个额外的处理
            Some(model) => {
                // 如果有记录，使用 id 对应的记录更新
                let mut active_model: watch_later::ActiveModel = model.into();
                active_model.path = Set(request.path);
                active_model.audio_path = Set(audio_path);
                active_model.enabled = Set(request.enabled);
                active_model.rule = Set(request.rule);
                active_model.filter_option = Set(filter_option);
                active_model.video_name = Set(video_name);
                Some(_ActiveModel::WatchLater(active_model))
            }
            None => {
                if id != 1 {
                    None
                } else {
                    // 如果没有记录且 id 为 1，插入一个新的稍后再看记录
                    Some(_ActiveModel::WatchLater(watch_later::ActiveModel {
                        path: Set(request.path),
                        audio_path: Set(audio_path),
                        enabled: Set(request.enabled),
                        rule: Set(request.rule),
                        filter_option: Set(filter_option),
                        video_name: Set(video_name),
                        ..Default::default()
                    }))
                }
            }
        },
        _ => return Err(InnerApiError::BadRequest("Invalid video source type".to_string()).into()),
    };
    let Some(active_model) = active_model else {
        return Err(InnerApiError::NotFound(id).into());
    };
    active_model.save(&db).await?;
    if should_reset_media {
        reset_media_download_status(source_filter, &db).await?;
    }
    Ok(ApiResponse::ok(UpdateVideoSourceResponse { rule_display }))
}

pub async fn remove_video_source(
    Path((source_type, id)): Path<(String, i32)>,
    Extension(db): Extension<DatabaseConnection>,
) -> Result<ApiResponse<bool>, ApiError> {
    // 不允许删除稍后再看
    let video_source: Option<VideoSourceEnum> = match source_type.as_str() {
        "collections" => collection::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        "favorites" => favorite::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        "submissions" => submission::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        "normal_videos" | "normal_video" => normal_video::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        _ => return Err(InnerApiError::BadRequest("Invalid video source type".to_string()).into()),
    };
    let Some(video_source) = video_source else {
        return Err(InnerApiError::NotFound(id).into());
    };
    let txn = db.begin().await?;
    page::Entity::delete_many()
        .filter(
            page::Column::VideoId.in_subquery(
                video::Entity::find()
                    .filter(video_source.filter_expr())
                    .select_only()
                    .column(video::Column::Id)
                    .as_query()
                    .to_owned(),
            ),
        )
        .exec(&txn)
        .await?;
    video::Entity::delete_many()
        .filter(video_source.filter_expr())
        .exec(&txn)
        .await?;
    video_source.delete_from_db(&txn).await?;
    txn.commit().await?;
    Ok(ApiResponse::ok(true))
}

pub async fn download_video_source(
    Path((source_type, id)): Path<(String, i32)>,
) -> Result<ApiResponse<bool>, ApiError> {
    crate::task::DownloadTaskManager::get()
        .download_source_once(&source_type, id)
        .await?;
    Ok(ApiResponse::ok(true))
}

pub async fn pause_video_source(Path((source_type, id)): Path<(String, i32)>) -> Result<ApiResponse<bool>, ApiError> {
    crate::task::DownloadTaskManager::get()
        .pause_source(&source_type, id)
        .await?;
    Ok(ApiResponse::ok(true))
}

pub async fn resume_video_source(Path((source_type, id)): Path<(String, i32)>) -> Result<ApiResponse<bool>, ApiError> {
    crate::task::DownloadTaskManager::get()
        .resume_source(&source_type, id)
        .await?;
    Ok(ApiResponse::ok(true))
}

pub async fn evaluate_video_source(
    Path((source_type, id)): Path<(String, i32)>,
    Extension(db): Extension<DatabaseConnection>,
) -> Result<ApiResponse<bool>, ApiError> {
    // 找出对应 source 的规则与 video 筛选条件
    let (rule, filter_condition) = match source_type.as_str() {
        "collections" => (
            collection::Entity::find_by_id(id)
                .select_only()
                .column(collection::Column::Rule)
                .into_tuple::<Option<Rule>>()
                .one(&db)
                .await?
                .and_then(|r| r),
            video::Column::CollectionId.eq(id),
        ),
        "favorites" => (
            favorite::Entity::find_by_id(id)
                .select_only()
                .column(favorite::Column::Rule)
                .into_tuple::<Option<Rule>>()
                .one(&db)
                .await?
                .and_then(|r| r),
            video::Column::FavoriteId.eq(id),
        ),
        "submissions" => (
            submission::Entity::find_by_id(id)
                .select_only()
                .column(submission::Column::Rule)
                .into_tuple::<Option<Rule>>()
                .one(&db)
                .await?
                .and_then(|r| r),
            video::Column::SubmissionId.eq(id),
        ),
        "normal_videos" | "normal_video" => (
            normal_video::Entity::find_by_id(id)
                .select_only()
                .column(normal_video::Column::Rule)
                .into_tuple::<Option<Rule>>()
                .one(&db)
                .await?
                .and_then(|r| r),
            video::Column::NormalVideoId.eq(id),
        ),
        "watch_later" => (
            watch_later::Entity::find_by_id(id)
                .select_only()
                .column(watch_later::Column::Rule)
                .into_tuple::<Option<Rule>>()
                .one(&db)
                .await?
                .and_then(|r| r),
            video::Column::WatchLaterId.eq(id),
        ),
        _ => return Err(InnerApiError::BadRequest("Invalid video source type".to_string()).into()),
    };
    let videos: Vec<(video::Model, Vec<page::Model>)> = video::Entity::find()
        .filter(filter_condition)
        .find_with_related(page::Entity)
        .all(&db)
        .await?;
    let video_should_download_pairs = videos
        .into_iter()
        .map(|(video, pages)| (video.id, rule.evaluate_model(&video, &pages)))
        .collect::<Vec<(i32, bool)>>();
    let txn = db.begin().await?;
    for chunk in video_should_download_pairs.chunks(500) {
        let sql = format!(
            "WITH tempdata(id, should_download) AS (VALUES {}) \
            UPDATE video \
            SET should_download = tempdata.should_download \
            FROM tempdata \
            WHERE video.id = tempdata.id",
            chunk.iter().map(|item| format!("({}, {})", item.0, item.1)).join(", ")
        );
        txn.execute_unprepared(&sql).await?;
    }
    txn.commit().await?;
    Ok(ApiResponse::ok(true))
}

pub async fn full_sync_video_source(
    Path((source_type, id)): Path<(String, i32)>,
    Extension(db): Extension<DatabaseConnection>,
    Extension(bili_client): Extension<Arc<BiliClient>>,
    Json(request): Json<FullSyncVideoSourceRequest>,
) -> Result<ApiResponse<FullSyncVideoSourceResponse>, ApiError> {
    let video_source: Option<VideoSourceEnum> = match source_type.as_str() {
        "collections" => collection::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        "favorites" => favorite::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        "submissions" => submission::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        "normal_videos" | "normal_video" => normal_video::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        "watch_later" => watch_later::Entity::find_by_id(id).one(&db).await?.map(Into::into),
        _ => return Err(InnerApiError::BadRequest("Invalid video source type".to_string()).into()),
    };
    let Some(video_source) = video_source else {
        return Err(InnerApiError::NotFound(id).into());
    };
    let credential = &VersionedConfig::get().read().credential;
    let filter_expr = video_source.filter_expr();
    let (_, video_streams) = video_source.refresh(&bili_client, credential, &db).await?;
    let all_videos = video_streams
        .try_collect::<Vec<_>>()
        .await
        .context("failed to read all videos from video stream")?;
    let all_bvids = all_videos.into_iter().map(|v| v.bvid_owned()).collect::<HashSet<_>>();
    let videos_to_remove = video::Entity::find()
        .filter(video::Column::Bvid.is_not_in(all_bvids).and(filter_expr))
        .select_only()
        .columns([video::Column::Id, video::Column::Path])
        .into_tuple::<(i32, String)>()
        .all(&db)
        .await?;
    if videos_to_remove.is_empty() {
        return Ok(ApiResponse::ok(FullSyncVideoSourceResponse {
            removed_count: 0,
            warnings: None,
        }));
    }
    let remove_count = videos_to_remove.len();
    let (video_ids, video_paths): (Vec<i32>, Vec<String>) = videos_to_remove.into_iter().unzip();
    let txn = db.begin().await?;
    page::Entity::delete_many()
        .filter(page::Column::VideoId.is_in(video_ids.iter().copied()))
        .exec(&txn)
        .await?;
    video::Entity::delete_many()
        .filter(video::Column::Id.is_in(video_ids))
        .exec(&txn)
        .await?;
    txn.commit().await?;
    let warnings = if request.delete_local {
        let tasks = video_paths
            .into_iter()
            .filter_map(|path| {
                if path.is_empty() {
                    None
                } else {
                    Some(async move {
                        tokio::fs::remove_dir_all(&path)
                            .await
                            .with_context(|| format!("failed to remove {path}"))?;
                        Result::<_, anyhow::Error>::Ok(())
                    })
                }
            })
            .collect::<FuturesUnordered<_>>();
        Some(
            tasks
                .filter_map(|res| futures::future::ready(res.err().map(|e| format!("{:#}", e))))
                .collect::<Vec<_>>()
                .await,
        )
    } else {
        None
    };
    Ok(ApiResponse::ok(FullSyncVideoSourceResponse {
        removed_count: remove_count,
        warnings,
    }))
}

fn build_filter_option(
    download_mode: NormalVideoDownloadMode,
    audio_format: Option<crate::bilibili::AudioFormat>,
    audio_path: Option<String>,
) -> Result<(serde_json::Value, Option<String>), ApiError> {
    let mut filter_option = VersionedConfig::get().read().filter_option.clone();
    filter_option.audio_only = matches!(download_mode, NormalVideoDownloadMode::Audio);
    filter_option.save_audio = matches!(download_mode, NormalVideoDownloadMode::VideoAudio);
    if let Some(audio_format) = audio_format {
        filter_option.audio_format = audio_format;
    }
    let audio_path = if matches!(download_mode, NormalVideoDownloadMode::VideoAudio) {
        let audio_path = audio_path
            .map(|path| path.trim().to_string())
            .filter(|path| !path.is_empty());
        if audio_path.is_none() {
            return Err(InnerApiError::BadRequest("同时下载视频和音频时，请指定音频存储位置".to_string()).into());
        }
        audio_path
    } else {
        None
    };
    filter_option.audio_path = audio_path.clone();
    Ok((serde_json::to_value(filter_option)?, audio_path))
}

/// 新增收藏夹订阅
pub async fn insert_favorite(
    Extension(db): Extension<DatabaseConnection>,
    Extension(bili_client): Extension<Arc<BiliClient>>,
    ValidatedJson(request): ValidatedJson<InsertFavoriteRequest>,
) -> Result<ApiResponse<bool>, ApiError> {
    let credential = &VersionedConfig::get().read().credential;
    let favorite = FavoriteList::new(bili_client.as_ref(), request.fid.to_string(), credential);
    let favorite_info = favorite.get_info().await?;
    let (filter_option, audio_path) = build_filter_option(request.download_mode, request.audio_format, request.audio_path)?;
    favorite::Entity::insert(favorite::ActiveModel {
        f_id: Set(favorite_info.id),
        name: Set(favorite_info.title.clone()),
        path: Set(request.path),
        audio_path: Set(audio_path),
        filter_option: Set(Some(filter_option)),
        enabled: Set(false),
        ..Default::default()
    })
    .exec(&db)
    .await?;
    Ok(ApiResponse::ok(true))
}

/// 新增合集/列表订阅
pub async fn insert_collection(
    Extension(db): Extension<DatabaseConnection>,
    Extension(bili_client): Extension<Arc<BiliClient>>,
    ValidatedJson(request): ValidatedJson<InsertCollectionRequest>,
) -> Result<ApiResponse<bool>, ApiError> {
    let credential = &VersionedConfig::get().read().credential;
    let collection = Collection::new(
        bili_client.as_ref(),
        CollectionItem {
            sid: request.sid.to_string(),
            mid: request.mid.to_string(),
            collection_type: request.collection_type,
        },
        credential,
    );
    let collection_info = collection.get_info().await?;
    let (filter_option, audio_path) = build_filter_option(request.download_mode, request.audio_format, request.audio_path)?;
    collection::Entity::insert(collection::ActiveModel {
        s_id: Set(collection_info.sid),
        m_id: Set(collection_info.mid),
        r#type: Set(collection_info.collection_type.into()),
        name: Set(collection_info.name.clone()),
        path: Set(request.path),
        audio_path: Set(audio_path),
        filter_option: Set(Some(filter_option)),
        enabled: Set(false),
        ..Default::default()
    })
    .exec(&db)
    .await?;

    Ok(ApiResponse::ok(true))
}

/// 新增投稿订阅
pub async fn insert_submission(
    Extension(db): Extension<DatabaseConnection>,
    Extension(bili_client): Extension<Arc<BiliClient>>,
    ValidatedJson(request): ValidatedJson<InsertSubmissionRequest>,
) -> Result<ApiResponse<bool>, ApiError> {
    let credential = &VersionedConfig::get().read().credential;
    let submission = Submission::new(bili_client.as_ref(), request.upper_id.to_string(), credential);
    let upper = submission.get_info().await?;
    let (filter_option, audio_path) = build_filter_option(request.download_mode, request.audio_format, request.audio_path)?;
    submission::Entity::insert(submission::ActiveModel {
        upper_id: Set(upper.mid.parse()?),
        upper_name: Set(upper.name),
        path: Set(request.path),
        audio_path: Set(audio_path),
        filter_option: Set(Some(filter_option)),
        enabled: Set(false),
        ..Default::default()
    })
    .exec(&db)
    .await?;
    Ok(ApiResponse::ok(true))
}
