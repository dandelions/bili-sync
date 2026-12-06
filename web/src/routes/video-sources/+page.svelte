<script lang="ts">
	import { onMount } from 'svelte';
	import { Button } from '$lib/components/ui/button/index.js';
	import { Switch } from '$lib/components/ui/switch/index.js';
	import { Input } from '$lib/components/ui/input/index.js';
	import { Label } from '$lib/components/ui/label/index.js';
	import { Checkbox } from '$lib/components/ui/checkbox/index.js';
	import { Badge } from '$lib/components/ui/badge/index.js';
	import * as Table from '$lib/components/ui/table/index.js';
	import * as Tabs from '$lib/components/ui/tabs/index.js';
	import * as Dialog from '$lib/components/ui/dialog/index.js';
	import CircleCheckBigIcon from '@lucide/svelte/icons/circle-check-big';
	import CircleXIcon from '@lucide/svelte/icons/circle-x';
	import DownloadIcon from '@lucide/svelte/icons/download';
	import PauseIcon from '@lucide/svelte/icons/pause';
	import PlayIcon from '@lucide/svelte/icons/play';
	import ClockIcon from '@lucide/svelte/icons/clock';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import HeartIcon from '@lucide/svelte/icons/heart';
	import InfoIcon from '@lucide/svelte/icons/info';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import SquarePenIcon from '@lucide/svelte/icons/square-pen';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import UserIcon from '@lucide/svelte/icons/user';
	import VideoIcon from '@lucide/svelte/icons/video';
	import * as Tooltip from '$lib/components/ui/tooltip/index.js';
	import { toast } from 'svelte-sonner';
	import { setBreadcrumb } from '$lib/stores/breadcrumb';
	import type {
		ApiError,
		AudioFormat,
		FilterOption,
		NormalVideoDownloadMode,
		VideoSourceDetail,
		VideoSourcesDetailsResponse,
		Rule
	} from '$lib/types';
	import api from '$lib/api';
	import RuleEditor from '$lib/components/rule-editor.svelte';
	import ListRestartIcon from '@lucide/svelte/icons/list-restart';
	import * as AlertDialog from '$lib/components/ui/alert-dialog/index.js';
	import FilterOptionEditor from '$lib/components/filter-option-editor.svelte';
	import VideoNameTemplateSelector from '$lib/components/video-name-template-selector.svelte';
	import DownloadPathSelector from '$lib/components/download-path-selector.svelte';
	import VideoSourceDownloadOptions from '$lib/components/video-source-download-options.svelte';
	import SearchBar from '$lib/components/search-bar.svelte';

	let videoSourcesData: VideoSourcesDetailsResponse | null = null;
	let loading = false;
	let activeTab = 'favorites';
	let sourceSearchQuery = '';
	let globalFilterOption: FilterOption | null = null;
	let globalVideoName = '';

	let allExistingPaths: string[] = [];
	$: {
		if (!videoSourcesData) {
			allExistingPaths = [];
		} else {
			const set = new Set<string>();
			const sources = [
				...(videoSourcesData.favorites || []),
				...(videoSourcesData.collections || []),
				...(videoSourcesData.submissions || []),
				...(videoSourcesData.normal_videos || [])
			];
			for (const s of sources) {
				if (s.path && s.path.trim()) {
					set.add(s.path.trim());
				}
				if (s.audioPath && s.audioPath.trim()) {
					set.add(s.audioPath.trim());
				}
			}
			allExistingPaths = Array.from(set);
		}
	}

	// 添加对话框状态
	let showAddDialog = false;
	let addDialogType: 'favorites' | 'collections' | 'submissions' | 'normal_videos' = 'favorites';
	let adding = false;

	// 编辑对话框状态
	let showEditDialog = false;
	let editingSource: VideoSourceDetail | null = null;
	let editingType = '';
	let editingIdx: number = 0;
	let saving = false;
	let useCustomFilterOption = false;
	let editFilterOption: FilterOption | null = null;

	function normalizeFilterOption(option: FilterOption): FilterOption {
		return {
			...option,
			audio_only: option.audio_only ?? false,
			save_audio: option.save_audio ?? false,
			audio_format: option.audio_format ?? 'm4a',
			audio_path: option.audio_path ?? null
		};
	}

	function isSourceSaveAudio(source: VideoSourceDetail): boolean {
		return (
			(source.filterOption ? source.filterOption.save_audio : globalFilterOption?.save_audio) ??
			false
		);
	}

	$: isEditSaveAudio =
		(useCustomFilterOption ? editFilterOption?.save_audio : globalFilterOption?.save_audio) ??
		false;
	$: isEditAudioOnly =
		(useCustomFilterOption ? editFilterOption?.audio_only : globalFilterOption?.audio_only) ??
		false;

	// 规则评估对话框状态
	let showEvaluateDialog = false;
	let evaluateSource: VideoSourceDetail | null = null;
	let evaluateType = '';
	let evaluating = false;

	// 删除对话框状态
	let showRemoveDialog = false;
	let removeSource: VideoSourceDetail | null = null;
	let removeType = '';
	let removeIdx: number = 0;
	let removing = false;

	// 全量更新对话框状态
	let showFullSyncDialog = false;
	let fullSyncSource: VideoSourceDetail | null = null;
	let fullSyncType = '';
	let fullSyncDeleteLocal = false;
	let fullSyncing = false;
	let downloadingSourceId: string | null = null;
	let sourceTaskStatus: {
		source_type: string | null;
		source_id: number | null;
		is_running: boolean;
		is_paused: boolean;
	} = {
		source_type: null,
		source_id: null,
		is_running: false,
		is_paused: false
	};
	let sourceTaskActionId: string | null = null;

	// 编辑表单数据
	let editForm = {
		path: '',
		audioPath: '',
		videoName: '',
		enabled: false,
		rule: null as Rule | null,
		useDynamicApi: null as boolean | null,
		downloadMode: 'video' as NormalVideoDownloadMode,
		audioFormat: 'm4a' as AudioFormat
	};

	// 表单数据
	let favoriteForm = {
		fid: '',
		path: '',
		audioPath: '',
		downloadMode: 'video' as NormalVideoDownloadMode,
		audioFormat: 'm4a' as AudioFormat
	};
	let collectionForm = {
		sid: '',
		mid: '',
		collection_type: '2',
		path: '',
		audioPath: '',
		downloadMode: 'video' as NormalVideoDownloadMode,
		audioFormat: 'm4a' as AudioFormat
	}; // 默认为合集
	let submissionForm = {
		upper_id: '',
		path: '',
		audioPath: '',
		downloadMode: 'video' as NormalVideoDownloadMode,
		audioFormat: 'm4a' as AudioFormat
	};
	let normalVideoForm: {
		video: string;
		path: string;
		audioPath: string;
		videoName: string;
		downloadMode: NormalVideoDownloadMode;
		audioFormat: AudioFormat;
		enabled: boolean;
	} = {
		video: '',
		path: '',
		audioPath: '',
		videoName: '',
		downloadMode: 'video',
		audioFormat: 'm4a',
		enabled: false
	};

	const TAB_CONFIG = {
		favorites: { label: '收藏夹', icon: HeartIcon },
		collections: { label: '合集 / 列表', icon: FolderIcon },
		submissions: { label: '用户投稿', icon: UserIcon },
		normal_videos: { label: '普通视频', icon: VideoIcon },
		watch_later: { label: '稍后再看', icon: ClockIcon }
	} as const;

	// 数据加载
	async function loadVideoSources() {
		loading = true;
		try {
			const [response, configResponse] = await Promise.all([
				api.getVideoSourcesDetails(),
				api.getConfig()
			]);
			videoSourcesData = response.data;
			globalFilterOption = normalizeFilterOption(configResponse.data.filter_option);
			globalVideoName = configResponse.data.video_name ?? '';
		} catch (error) {
			toast.error('加载视频源失败', {
				description: (error as ApiError).message
			});
		} finally {
			loading = false;
		}
	}

	// 打开编辑对话框
	function openEditDialog(type: string, source: VideoSourceDetail, idx: number) {
		editingSource = source;
		editingType = type;
		editingIdx = idx;
		const filterOption = source.filterOption ?? globalFilterOption!;
		editForm = {
			path: source.path,
			audioPath: source.audioPath ?? filterOption.audio_path ?? '',
			videoName: source.videoName ?? '',
			enabled: source.enabled,
			useDynamicApi: source.useDynamicApi,
			rule: source.rule,
			downloadMode: filterOption.audio_only
				? 'audio'
				: filterOption.save_audio
					? 'video_audio'
					: 'video',
			audioFormat: filterOption.audio_format ?? 'm4a'
		};
		useCustomFilterOption = source.filterOption !== null;
		editFilterOption = normalizeFilterOption(structuredClone(filterOption));
		showEditDialog = true;
	}

	function openEvaluateRules(type: string, source: VideoSourceDetail) {
		evaluateSource = source;
		evaluateType = type;
		showEvaluateDialog = true;
	}

	function openRemoveDialog(type: string, source: VideoSourceDetail, idx: number) {
		removeSource = source;
		removeType = type;
		removeIdx = idx;
		showRemoveDialog = true;
	}

	function openFullSyncDialog(type: string, source: VideoSourceDetail) {
		fullSyncSource = source;
		fullSyncType = type;
		fullSyncDeleteLocal = false;
		showFullSyncDialog = true;
	}

	async function downloadVideoSource(type: string, source: VideoSourceDetail) {
		const key = `${type}:${source.id}`;
		if (downloadingSourceId) return;
		downloadingSourceId = key;
		try {
			await api.downloadVideoSource(type, source.id);
			toast.success('已触发下载任务', { description: `视频源「${source.name}」将开始下载` });
		} catch (error) {
			toast.error('触发下载任务失败', { description: (error as ApiError).message });
		} finally {
			downloadingSourceId = null;
		}
	}

	function isSourceTaskActive(type: string, source: VideoSourceDetail) {
		return (
			sourceTaskStatus.source_type === type &&
			sourceTaskStatus.source_id === source.id &&
			(sourceTaskStatus.is_running || sourceTaskStatus.is_paused)
		);
	}

	async function toggleSourceTask(type: string, source: VideoSourceDetail) {
		const key = `${type}:${source.id}`;
		if (sourceTaskActionId) return;
		sourceTaskActionId = key;
		try {
			if (sourceTaskStatus.is_paused && isSourceTaskActive(type, source)) {
				await api.resumeVideoSource(type, source.id);
				toast.success('已恢复下载', { description: `视频源「${source.name}」将继续下载` });
			} else if (isSourceTaskActive(type, source)) {
				await api.pauseVideoSource(type, source.id);
				toast.success('已请求暂停', { description: '任务将在当前下载边界停止' });
			}
		} catch (error) {
			toast.error('操作下载任务失败', { description: (error as ApiError).message });
		} finally {
			sourceTaskActionId = null;
		}
	}

	async function fullSyncVideoSource() {
		if (!fullSyncSource) return;
		fullSyncing = true;
		try {
			let response = await api.fullSyncVideoSource(fullSyncType, fullSyncSource.id, {
				delete_local: fullSyncDeleteLocal
			});
			if (response && response.data) {
				showFullSyncDialog = false;
				toast.success('全量更新成功', {
					description: `已移除 ${response.data.removed_count} 个不存在的视频`
				});
				if (response.data.warnings && response.data.warnings.length > 0) {
					toast.warning('部分本地文件夹删除失败', {
						description: response.data.warnings.join('\n'),
						duration: 10000,
						descriptionClass: 'whitespace-pre-line'
					});
				}
			} else {
				toast.error('全量更新失败');
			}
		} catch (error) {
			toast.error('全量更新失败', {
				description: (error as ApiError).message
			});
		} finally {
			fullSyncing = false;
		}
	}

	// 保存编辑
	async function saveEdit() {
		if (!editingSource) return;

		if (!editForm.path?.trim()) {
			toast.error(isEditSaveAudio ? '视频存储位置不能为空' : '路径不能为空');
			return;
		}
		if (isEditSaveAudio && !editForm.audioPath?.trim()) {
			toast.error('同时下载视频和音频时，请指定音频存储位置');
			return;
		}
		const trimmedAudioPath = isEditSaveAudio ? editForm.audioPath.trim() : '';
		const filterOptionPayload =
			useCustomFilterOption && editFilterOption
				? {
						...editFilterOption,
						audio_path: trimmedAudioPath || null
					}
				: null;
		saving = true;
		try {
			let response = await api.updateVideoSource(editingType, editingSource.id, {
				path: editForm.path.trim(),
				audioPath: trimmedAudioPath,
				videoName: editForm.videoName.trim() ? editForm.videoName.trim() : '',
				enabled: editForm.enabled,
				rule: editForm.rule,
				useDynamicApi: editForm.useDynamicApi,
				filterOption: filterOptionPayload
			});
			// 更新本地数据
			if (videoSourcesData && editingSource) {
				const sources = videoSourcesData[
					editingType as keyof VideoSourcesDetailsResponse
				] as VideoSourceDetail[];
				sources[editingIdx] = {
					...sources[editingIdx],
					path: editForm.path.trim(),
					audioPath: trimmedAudioPath || null,
					videoName: editForm.videoName.trim() ? editForm.videoName.trim() : null,
					enabled: editForm.enabled,
					rule: editForm.rule,
					useDynamicApi: editForm.useDynamicApi,
					filterOption: filterOptionPayload ? structuredClone(filterOptionPayload) : null,
					ruleDisplay: response.data.ruleDisplay
				};
				videoSourcesData = { ...videoSourcesData };
			}
			showEditDialog = false;
			toast.success('保存成功');
		} catch (error) {
			toast.error('保存失败', {
				description: (error as ApiError).message
			});
		} finally {
			saving = false;
		}
	}

	async function evaluateRules() {
		if (!evaluateSource) return;
		evaluating = true;
		try {
			let response = await api.evaluateVideoSourceRules(evaluateType, evaluateSource.id);
			if (response && response.data) {
				showEvaluateDialog = false;
				toast.success('重新评估规则成功');
			} else {
				toast.error('重新评估规则失败');
			}
		} catch (error) {
			toast.error('重新评估规则失败', {
				description: (error as ApiError).message
			});
		} finally {
			evaluating = false;
		}
	}

	async function removeVideoSource() {
		if (!removeSource) return;
		removing = true;
		try {
			let response = await api.removeVideoSource(removeType, removeSource.id);
			if (response && response.data) {
				if (videoSourcesData) {
					const sources = videoSourcesData[
						removeType as keyof VideoSourcesDetailsResponse
					] as VideoSourceDetail[];
					sources.splice(removeIdx, 1);
					videoSourcesData = { ...videoSourcesData };
				}
				showRemoveDialog = false;
				toast.success('删除视频源成功');
			} else {
				toast.error('删除视频源失败');
			}
		} catch (error) {
			toast.error('删除视频源失败', {
				description: (error as ApiError).message
			});
		} finally {
			removing = false;
		}
	}

	function getSourcesForTab(tabValue: string): VideoSourceDetail[] {
		if (!videoSourcesData) return [];
		const sources = videoSourcesData[
			tabValue as keyof VideoSourcesDetailsResponse
		] as VideoSourceDetail[];
		const query = sourceSearchQuery.trim().toLocaleLowerCase();
		if (!query) return sources;
		return sources.filter((source) =>
			[source.name, source.path, source.audioPath ?? '', source.videoName ?? ''].some((value) =>
				value.toLocaleLowerCase().includes(query)
			)
		);
	}

	// 打开添加对话框
	function openAddDialog(type: 'favorites' | 'collections' | 'submissions' | 'normal_videos') {
		addDialogType = type;
		// 重置表单
		favoriteForm = {
			fid: '',
			path: '',
			audioPath: '',
			downloadMode: 'video',
			audioFormat: 'm4a'
		};
		collectionForm = {
			sid: '',
			mid: '',
			collection_type: '2',
			path: '',
			audioPath: '',
			downloadMode: 'video',
			audioFormat: 'm4a'
		};
		submissionForm = {
			upper_id: '',
			path: '',
			audioPath: '',
			downloadMode: 'video',
			audioFormat: 'm4a'
		};
		normalVideoForm = {
			video: '',
			path: '',
			audioPath: '',
			videoName: '',
			downloadMode: 'video',
			audioFormat: 'm4a',
			enabled: false
		};
		showAddDialog = true;
	}

	// 处理添加
	async function handleAdd() {
		adding = true;
		try {
			switch (addDialogType) {
				case 'favorites':
					if (!favoriteForm.fid || !favoriteForm.path.trim()) {
						toast.error('请填写完整的收藏夹信息');
						return;
					}
					if (favoriteForm.downloadMode === 'video_audio' && !favoriteForm.audioPath.trim()) {
						toast.error('同时下载视频和音频时，请指定音频存储位置');
						return;
					}
					await api.insertFavorite({
						fid: parseInt(favoriteForm.fid),
						path: favoriteForm.path.trim(),
						audioPath: favoriteForm.audioPath.trim() || undefined,
						downloadMode: favoriteForm.downloadMode,
						audioFormat: favoriteForm.audioFormat
					});
					break;
				case 'collections':
					if (!collectionForm.sid || !collectionForm.mid || !collectionForm.path.trim()) {
						toast.error('请填写完整的合集信息');
						return;
					}
					if (collectionForm.downloadMode === 'video_audio' && !collectionForm.audioPath.trim()) {
						toast.error('同时下载视频和音频时，请指定音频存储位置');
						return;
					}
					await api.insertCollection({
						sid: parseInt(collectionForm.sid),
						mid: parseInt(collectionForm.mid),
						collection_type: parseInt(collectionForm.collection_type),
						path: collectionForm.path.trim(),
						audioPath: collectionForm.audioPath.trim() || undefined,
						downloadMode: collectionForm.downloadMode,
						audioFormat: collectionForm.audioFormat
					});
					break;
				case 'submissions':
					if (!submissionForm.upper_id || !submissionForm.path.trim()) {
						toast.error('请填写完整的用户投稿信息');
						return;
					}
					if (submissionForm.downloadMode === 'video_audio' && !submissionForm.audioPath.trim()) {
						toast.error('同时下载视频和音频时，请指定音频存储位置');
						return;
					}
					await api.insertSubmission({
						upper_id: parseInt(submissionForm.upper_id),
						path: submissionForm.path.trim(),
						audioPath: submissionForm.audioPath.trim() || undefined,
						downloadMode: submissionForm.downloadMode,
						audioFormat: submissionForm.audioFormat
					});
					break;
				case 'normal_videos':
					if (!normalVideoForm.video.trim() || !normalVideoForm.path.trim()) {
						toast.error('请填写完整的普通视频信息');
						return;
					}
					if (normalVideoForm.downloadMode === 'video_audio' && !normalVideoForm.audioPath.trim()) {
						toast.error('同时下载视频和音频时，请指定音频的存储位置');
						return;
					}
					await api.insertNormalVideo({
						...normalVideoForm,
						path: normalVideoForm.path.trim(),
						audioPath:
							normalVideoForm.downloadMode === 'video_audio'
								? normalVideoForm.audioPath.trim()
								: undefined
					});
					break;
			}

			toast.success('添加成功');
			showAddDialog = false;
			loadVideoSources(); // 重新加载数据
		} catch (error) {
			toast.error('添加失败', {
				description: (error as ApiError).message
			});
		} finally {
			adding = false;
		}
	}

	// 初始化
	onMount(() => {
		setBreadcrumb([{ label: '视频源' }]);
		loadVideoSources();
		const unsubscribeTasks = api.subscribeToTasks((data) => {
			sourceTaskStatus = {
				source_type: data.source_type,
				source_id: data.source_id,
				is_running: data.is_running,
				is_paused: data.is_paused
			};
		});
		return unsubscribeTasks;
	});
</script>

<svelte:head>
	<title>视频源管理 - Bili Sync</title>
</svelte:head>

<div class="space-y-6">
	{#if loading}
		<div class="flex items-center justify-center py-12">
			<div class="text-muted-foreground">加载中...</div>
		</div>
	{:else if videoSourcesData}
		<Tabs.Root bind:value={activeTab} class="w-full">
			<Tabs.List class="grid w-full grid-cols-5">
				{#each Object.entries(TAB_CONFIG) as [key, config] (key)}
					<Tabs.Trigger value={key} class="relative">
						{config.label}
					</Tabs.Trigger>
				{/each}
			</Tabs.List>
			{#each Object.entries(TAB_CONFIG) as [key, config] (key)}
				{@const sources = getSourcesForTab(key)}
				<Tabs.Content value={key} class="mt-6">
					<div class="mb-4 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
						<SearchBar
							placeholder="搜索名称、路径或文件名模板"
							value={sourceSearchQuery}
							searchOnInput={true}
							onSearch={(value) => (sourceSearchQuery = value)}
						/>
						{#if key === 'favorites' || key === 'collections' || key === 'submissions' || key === 'normal_videos'}
							<Button size="sm" onclick={() => openAddDialog(key)} class="flex items-center gap-2">
								<PlusIcon class="h-4 w-4" />
								手动添加
							</Button>
						{/if}
					</div>
					{#if sources.length > 0}
						<div class="overflow-x-auto">
							<Table.Root>
								<Table.Header>
									<Table.Row>
										<Table.Head class="w-[20%]">名称</Table.Head>
										<Table.Head class="w-[30%]">下载路径</Table.Head>
										<Table.Head class="w-[15%]">最新视频时间</Table.Head>
										<Table.Head class="w-[15%]">过滤规则</Table.Head>
										<Table.Head class="w-[10%]">启用状态</Table.Head>
										<Table.Head class="w-[10%] text-right">操作</Table.Head>
									</Table.Row>
								</Table.Header>
								<Table.Body>
									{#each sources as source, index (index)}
										<Table.Row>
											<Table.Cell class="font-medium">{source.name}</Table.Cell>
											<Table.Cell>
												{#if isSourceSaveAudio(source)}
													{@const effectiveAudioPath =
														source.audioPath ||
														source.filterOption?.audio_path ||
														source.path ||
														'未设置'}
													<div class="flex flex-col gap-1.5">
														<div
															class="bg-secondary hover:bg-secondary/80 flex w-fit cursor-text items-center gap-2 rounded-md px-2.5 py-1.5 transition-colors"
														>
															<FolderIcon class="text-foreground/70 h-3.5 w-3.5 shrink-0" />
															<span class="text-muted-foreground text-xs">视频:</span>
															<span
																class="text-foreground/70 font-mono text-xs font-medium select-text"
															>
																{source.path || '未设置'}
															</span>
														</div>
														<div
															class="bg-secondary hover:bg-secondary/80 flex w-fit cursor-text items-center gap-2 rounded-md px-2.5 py-1.5 transition-colors"
														>
															<FolderIcon class="text-foreground/70 h-3.5 w-3.5 shrink-0" />
															<span class="text-muted-foreground text-xs">音频:</span>
															<span
																class="text-foreground/70 font-mono text-xs font-medium select-text"
															>
																{effectiveAudioPath}
															</span>
														</div>
													</div>
												{:else}
													<div
														class="bg-secondary hover:bg-secondary/80 flex w-fit cursor-text items-center gap-2 rounded-md px-2.5 py-1.5 transition-colors"
													>
														<FolderIcon class="text-foreground/70 h-3.5 w-3.5 shrink-0" />
														<span
															class="text-foreground/70 font-mono text-xs font-medium select-text"
														>
															{source.path || '未设置'}
														</span>
													</div>
												{/if}
											</Table.Cell>
											<Table.Cell>
												{#if source.latestRowAt}
													<Badge variant="secondary" class="flex w-fit items-center gap-1.5">
														{new Date(source.latestRowAt).toLocaleString('zh-CN')}
													</Badge>
												{:else}
													<Badge variant="secondary" class="flex w-fit items-center gap-1.5">
														-
													</Badge>
												{/if}
											</Table.Cell>
											<Table.Cell>
												{#if source.rule && source.rule.length > 0}
													<Tooltip.Root disableHoverableContent={true}>
														<Tooltip.Trigger>
															<Badge
																variant="secondary"
																class="flex w-fit cursor-help items-center gap-1.5"
															>
																{source.rule.length} 条规则
															</Badge>
														</Tooltip.Trigger>
														<Tooltip.Content>
															<p class="text-xs">{source.ruleDisplay}</p>
														</Tooltip.Content>
													</Tooltip.Root>
												{:else}
													<Badge variant="secondary" class="flex w-fit items-center gap-1.5">
														-
													</Badge>
												{/if}
											</Table.Cell>
											<Table.Cell>
												{#if source.enabled}
													<Badge
														class="flex w-fit items-center gap-1.5 bg-emerald-700 text-emerald-100"
													>
														<CircleCheckBigIcon class="h-3 w-3" />
														已启用{#if key === 'submissions' && source.useDynamicApi !== null}{source.useDynamicApi
																? '（动态 API）'
																: ''}{/if}
													</Badge>
												{:else}
													<Badge class="flex w-fit items-center gap-1.5 bg-rose-700 text-rose-100 ">
														<CircleXIcon class="h-3 w-3" />
														已禁用
													</Badge>
												{/if}
											</Table.Cell>

											<Table.Cell class="text-right">
												<Tooltip.Root disableHoverableContent={true}>
													<Tooltip.Trigger>
														<Button
															size="sm"
															variant="outline"
															onclick={() => openEditDialog(key, source, index)}
															class="h-8 w-8 p-0"
														>
															<SquarePenIcon class="h-3 w-3" />
														</Button>
													</Tooltip.Trigger>
													<Tooltip.Content>
														<p class="text-xs">编辑</p>
													</Tooltip.Content>
												</Tooltip.Root>
												<Tooltip.Root disableHoverableContent={true}>
													<Tooltip.Trigger>
														<Button
															size="sm"
															variant="outline"
															onclick={() => openEvaluateRules(key, source)}
															class="h-8 w-8 p-0"
														>
															<ListRestartIcon class="h-3 w-3" />
														</Button>
													</Tooltip.Trigger>
													<Tooltip.Content>
														<p class="text-xs">重新评估规则</p>
													</Tooltip.Content>
												</Tooltip.Root>
												<Tooltip.Root disableHoverableContent={true}>
													<Tooltip.Trigger>
														<Button
															size="sm"
															variant="outline"
															onclick={() => downloadVideoSource(key, source)}
															disabled={downloadingSourceId === `${key}:${source.id}` ||
																isSourceTaskActive(key, source)}
															class="h-8 w-8 p-0"
														>
															<DownloadIcon
																class={downloadingSourceId === `${key}:${source.id}`
																	? 'h-3 w-3 animate-pulse'
																	: 'h-3 w-3'}
															/>
														</Button>
													</Tooltip.Trigger>
													<Tooltip.Content>
														<p class="text-xs">下载此视频源</p>
													</Tooltip.Content>
												</Tooltip.Root>
												{#if isSourceTaskActive(key, source)}
													<Tooltip.Root disableHoverableContent={true}>
														<Tooltip.Trigger>
															<Button
																size="sm"
																variant="outline"
																onclick={() => toggleSourceTask(key, source)}
																disabled={sourceTaskActionId === `${key}:${source.id}`}
																class="h-8 w-8 p-0"
															>
																{#if sourceTaskStatus.is_paused}
																	<PlayIcon class="h-3 w-3" />
																{:else}
																	<PauseIcon class="h-3 w-3" />
																{/if}
															</Button>
														</Tooltip.Trigger>
														<Tooltip.Content>
															<p class="text-xs">
																{sourceTaskStatus.is_paused ? '恢复下载' : '暂停下载'}
															</p>
														</Tooltip.Content>
													</Tooltip.Root>
												{/if}
												<Tooltip.Root disableHoverableContent={true}>
													<Tooltip.Trigger>
														<Button
															size="sm"
															variant="outline"
															onclick={() => openFullSyncDialog(key, source)}
															class="h-8 w-8 p-0"
														>
															<RefreshCwIcon class="h-3 w-3" />
														</Button>
													</Tooltip.Trigger>
													<Tooltip.Content>
														<p class="text-xs">全量更新视频</p>
													</Tooltip.Content>
												</Tooltip.Root>
												{#if activeTab !== 'watch_later'}
													<Tooltip.Root disableHoverableContent={true}>
														<Tooltip.Trigger>
															<Button
																size="sm"
																variant="outline"
																onclick={() => openRemoveDialog(key, source, index)}
																class="h-8 w-8 p-0"
															>
																<Trash2Icon class="h-3 w-3" />
															</Button>
														</Tooltip.Trigger>
														<Tooltip.Content>
															<p class="text-xs">删除</p>
														</Tooltip.Content>
													</Tooltip.Root>
												{/if}
											</Table.Cell>
										</Table.Row>
									{/each}
								</Table.Body>
							</Table.Root>
						</div>
					{:else}
						<div class="flex flex-col items-center justify-center py-12">
							<svelte:component this={config.icon} class="text-muted-foreground mb-4 h-12 w-12" />
							<div class="text-muted-foreground mb-2 text-lg font-medium">暂无{config.label}</div>
							<p class="text-muted-foreground mb-4 text-center text-sm">
								{#if key === 'favorites'}
									还没有添加任何收藏夹订阅
								{:else if key === 'collections'}
									还没有添加任何合集或列表订阅
								{:else if key === 'submissions'}
									还没有添加任何用户投稿订阅
								{:else if key === 'normal_videos'}
									还没有添加任何普通视频
								{:else}
									还没有添加稍后再看订阅
								{/if}
							</p>
							{#if key === 'favorites' || key === 'collections' || key === 'submissions' || key === 'normal_videos'}
								<Button onclick={() => openAddDialog(key)} class="flex items-center gap-2">
									<PlusIcon class="h-4 w-4" />
									手动添加
								</Button>
							{/if}
						</div>
					{/if}
				</Tabs.Content>
			{/each}
		</Tabs.Root>
	{:else}
		<div class="flex flex-col items-center justify-center py-12">
			<div class="text-muted-foreground mb-2">加载失败</div>
			<p class="text-muted-foreground text-sm">请刷新页面重试</p>
			<Button class="mt-4" onclick={loadVideoSources}>重新加载</Button>
		</div>
	{/if}

	<!-- 编辑对话框 -->
	<Dialog.Root bind:open={showEditDialog}>
		<Dialog.Content
			class="no-scrollbar max-h-[85vh] max-w-[90vw]! overflow-y-auto lg:max-w-[70vw]!"
		>
			<Dialog.Title class="text-lg font-semibold">
				编辑视频源: {editingSource?.name || ''}
			</Dialog.Title>
			<div class="mt-6 space-y-6">
				<!-- 下载类型与路径 -->
				<VideoSourceDownloadOptions
					id="edit-download"
					bind:mode={editForm.downloadMode}
					bind:audioFormat={editForm.audioFormat}
					onModeChange={(mode) => {
						useCustomFilterOption = true;
						if (editFilterOption) {
							editFilterOption.audio_only = mode === 'audio';
							editFilterOption.save_audio = mode === 'video_audio';
							if (mode === 'audio') editForm.audioPath = '';
						}
					}}
					onAudioFormatChange={(format) => {
						useCustomFilterOption = true;
						if (editFilterOption) editFilterOption.audio_format = format;
					}}
				/>
				<div class="space-y-4">
					<DownloadPathSelector
						id="edit-path"
						bind:value={editForm.path}
						existingPaths={allExistingPaths}
						label={isEditSaveAudio ? '视频存储位置' : isEditAudioOnly ? '音频存储位置' : '下载路径'}
						tooltipContent={isEditSaveAudio
							? '同时下载视频和音频时，视频及相关元数据文件的保存目标目录。'
							: '视频/音频文件的保存目标目录。'}
						placeholder={isEditSaveAudio
							? '请输入视频存储路径，例如：/path/to/video'
							: '请输入下载路径，例如：/path/to/download'}
					/>
					{#if isEditSaveAudio}
						<DownloadPathSelector
							id="edit-audio-path"
							bind:value={editForm.audioPath}
							existingPaths={allExistingPaths}
							label="音频存储位置"
							tooltipContent="同时下载视频和音频时，音频文件的保存目标目录，可与视频路径分开存储。"
							description="可指定独立目录分开存储音频，也可选择与视频相同的目录。"
							placeholder="请输入音频存储路径，例如：/path/to/audio"
						/>
					{/if}
				</div>

				<!-- 启用状态 -->
				<div class="flex items-center space-x-2">
					<Switch bind:checked={editForm.enabled} />
					<Label class="text-sm font-medium">启用此视频源</Label>
				</div>

				{#if editingType === 'submissions' && editForm.useDynamicApi !== null}
					<div class="flex items-center space-x-2">
						<Switch bind:checked={editForm.useDynamicApi} />
						<div class="flex items-center gap-1">
							<Label class="text-sm font-medium">使用动态 API 获取视频</Label>
							<Tooltip.Root>
								<Tooltip.Trigger>
									<InfoIcon class="text-muted-foreground h-3.5 w-3.5" />
								</Tooltip.Trigger>
								<Tooltip.Content>
									<p class="text-xs">
										只有使用动态 API 才能拉取到动态视频，但该接口不提供分页参数，每次请求只能拉取 12
										条视频。<br />这会一定程度上增加请求次数，用户可根据实际情况酌情选择，推荐仅在
										UP 主有较多动态视频时开启。
									</p>
								</Tooltip.Content>
							</Tooltip.Root>
						</div>
					</div>
				{/if}

				<!-- 规则编辑器 -->
				<div>
					<RuleEditor rule={editForm.rule} onRuleChange={(rule) => (editForm.rule = rule)} />
				</div>

				<!-- 视频文件名模板 -->
				<VideoNameTemplateSelector
					id="edit-video-name"
					bind:value={editForm.videoName}
					placeholder={globalVideoName || '{{title}}'}
					label="视频文件名模板"
					description="支持 Handlebars 模板语法。留空时使用全局配置。"
				/>

				<div class="space-y-4">
					<div class="flex items-center space-x-2">
						<Switch bind:checked={useCustomFilterOption} />
						<Label class="text-sm font-medium">覆盖全局流设置</Label>
					</div>
					{#if editFilterOption}
						<div class="border-muted ml-3 border-l-2 pl-6">
							<FilterOptionEditor
								bind:value={editFilterOption}
								disabled={!useCustomFilterOption}
								showDownloadMode={false}
							/>
						</div>
					{/if}
				</div>
			</div>
			<div class="mt-8 flex justify-end gap-3">
				<Button variant="outline" onclick={() => (showEditDialog = false)} disabled={saving}>
					取消
				</Button>
				<Button onclick={saveEdit} disabled={saving}>
					{saving ? '保存中...' : '保存'}
				</Button>
			</div>
		</Dialog.Content>
	</Dialog.Root>

	<AlertDialog.Root bind:open={showEvaluateDialog}>
		<AlertDialog.Content>
			<AlertDialog.Header>
				<AlertDialog.Title>重新评估规则</AlertDialog.Title>
				<AlertDialog.Description>
					确定要重新评估视频源 <strong>"{evaluateSource?.name}"</strong> 的过滤规则吗？<br />
					规则修改后默认仅对新视频生效，该操作可使用当前规则对数据库中已存在的历史视频进行重新评估，<span
						class="text-destructive font-medium">无法撤销</span
					>。<br />
				</AlertDialog.Description>
			</AlertDialog.Header>
			<AlertDialog.Footer>
				<AlertDialog.Cancel
					disabled={evaluating}
					onclick={() => {
						showEvaluateDialog = false;
					}}>取消</AlertDialog.Cancel
				>
				<AlertDialog.Action onclick={evaluateRules} disabled={evaluating}>
					{evaluating ? '重新评估中' : '确认重新评估'}
				</AlertDialog.Action>
			</AlertDialog.Footer>
		</AlertDialog.Content>
	</AlertDialog.Root>

	<AlertDialog.Root bind:open={showRemoveDialog}>
		<AlertDialog.Content>
			<AlertDialog.Header>
				<AlertDialog.Title>删除视频源</AlertDialog.Title>
				<AlertDialog.Description>
					确定要删除视频源 <strong>"{removeSource?.name}"</strong> 吗？<br />
					删除后该视频源相关的所有条目将从数据库中移除（不影响磁盘文件），该操作<span
						class="text-destructive font-medium">无法撤销</span
					>。<br />
				</AlertDialog.Description>
			</AlertDialog.Header>
			<AlertDialog.Footer>
				<AlertDialog.Cancel
					disabled={removing}
					onclick={() => {
						showRemoveDialog = false;
					}}>取消</AlertDialog.Cancel
				>
				<AlertDialog.Action onclick={removeVideoSource} disabled={removing}>
					{removing ? '删除中' : '删除'}
				</AlertDialog.Action>
			</AlertDialog.Footer>
		</AlertDialog.Content>
	</AlertDialog.Root>

	<AlertDialog.Root bind:open={showFullSyncDialog}>
		<AlertDialog.Content>
			<AlertDialog.Header>
				<AlertDialog.Title>全量更新视频</AlertDialog.Title>
				<AlertDialog.Description>
					确定要全量更新视频源 <strong>"{fullSyncSource?.name}"</strong> 吗？<br />
					该操作会获取该视频源下所有当前存在的视频，移除数据库中已不存在于该源的视频及其分页数据，<span
						class="text-destructive font-medium">无法撤销</span
					>。<br /><br />
					请谨慎对“稍后再看”执行全量更新操作，因为其视频源本身就具有较强的时效性，执行全量更新可能导致大量视频被移除。<br
					/>
				</AlertDialog.Description>
			</AlertDialog.Header>
			<div class="rounded-lg border border-orange-200 bg-orange-50 p-3">
				<div class="mb-2 flex items-center space-x-2">
					<Checkbox id="delete-local" bind:checked={fullSyncDeleteLocal} />
					<Label for="delete-local" class="text-sm font-medium text-orange-700">
						⚠️ 同时删除本地视频文件夹
					</Label>
				</div>
				<p class="text-xs leading-relaxed text-orange-700">
					删除多余视频时同时删除视频对应的本地文件夹，请谨慎勾选
				</p>
			</div>
			<AlertDialog.Footer>
				<AlertDialog.Cancel
					disabled={fullSyncing}
					onclick={() => {
						showFullSyncDialog = false;
					}}>取消</AlertDialog.Cancel
				>
				<AlertDialog.Action
					onclick={fullSyncVideoSource}
					disabled={fullSyncing}
					class="bg-amber-600 hover:bg-amber-700"
				>
					{fullSyncing ? '全量更新中' : '确认全量更新'}
				</AlertDialog.Action>
			</AlertDialog.Footer>
		</AlertDialog.Content>
	</AlertDialog.Root>

	<!-- 添加对话框 -->
	<Dialog.Root bind:open={showAddDialog}>
		<Dialog.Content class="max-h-[90vh] overflow-y-auto sm:max-w-[550px]">
			<Dialog.Title class="text-lg font-semibold">
				{#if addDialogType === 'favorites'}
					添加收藏夹
				{:else if addDialogType === 'collections'}
					添加合集
				{:else if addDialogType === 'submissions'}
					添加用户投稿
				{:else}
					添加普通视频
				{/if}
			</Dialog.Title>
			<div class="mt-4">
				{#if addDialogType === 'favorites'}
					<div class="space-y-4">
						<div>
							<Label for="fid" class="text-sm font-medium">收藏夹ID (fid)</Label>
							<Input
								id="fid"
								type="number"
								bind:value={favoriteForm.fid}
								placeholder="请输入收藏夹ID"
								class="mt-1"
							/>
						</div>
						<VideoSourceDownloadOptions
							id="favorite-download"
							bind:mode={favoriteForm.downloadMode}
							bind:audioFormat={favoriteForm.audioFormat}
						/>
					</div>
				{:else if addDialogType === 'collections'}
					<div class="space-y-4">
						<div>
							<Label for="collection-type" class="text-sm font-medium">合集类型</Label>
							<select
								id="collection-type"
								bind:value={collectionForm.collection_type}
								class="border-input bg-background ring-offset-background placeholder:text-muted-foreground focus-visible:ring-ring mt-1 flex h-10 w-full rounded-md border px-3 py-2 text-sm file:border-0 file:bg-transparent file:text-sm file:font-medium focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
							>
								<option value="1">列表 (Series)</option>
								<option value="2">合集 (Season)</option>
							</select>
						</div>
						<div class="grid grid-cols-2 gap-4">
							<div>
								<Label for="sid" class="text-sm font-medium">
									{collectionForm.collection_type === '1'
										? '列表ID (series_id)'
										: '合集ID (season_id)'}
								</Label>
								<Input
									id="sid"
									type="number"
									bind:value={collectionForm.sid}
									placeholder={collectionForm.collection_type === '1'
										? '请输入列表ID'
										: '请输入合集ID'}
									class="mt-1"
								/>
							</div>
							<div>
								<Label for="mid" class="text-sm font-medium">用户ID (mid)</Label>
								<Input
									id="mid"
									type="number"
									bind:value={collectionForm.mid}
									placeholder="请输入用户ID"
									class="mt-1"
								/>
							</div>
						</div>
						<p class="text-muted-foreground text-xs">可从合集/列表页面URL中获取相应ID</p>
						<VideoSourceDownloadOptions
							id="collection-download"
							bind:mode={collectionForm.downloadMode}
							bind:audioFormat={collectionForm.audioFormat}
						/>
					</div>
				{:else if addDialogType === 'submissions'}
					<div class="space-y-4">
						<div>
							<Label for="upper_id" class="text-sm font-medium">UP主ID (mid)</Label>
							<Input
								id="upper_id"
								type="number"
								bind:value={submissionForm.upper_id}
								placeholder="请输入UP主ID"
								class="mt-1"
							/>
						</div>
						<VideoSourceDownloadOptions
							id="submission-download"
							bind:mode={submissionForm.downloadMode}
							bind:audioFormat={submissionForm.audioFormat}
						/>
					</div>
				{:else}
					<div class="space-y-4">
						<div>
							<Label for="normal-video" class="text-sm font-medium">视频 BV / av / URL</Label>
							<Input
								id="normal-video"
								type="text"
								bind:value={normalVideoForm.video}
								placeholder="BV...、av123 或 bilibili.com/video/BV..."
								class="mt-1"
							/>
						</div>
						<div>
							<Label for="normal-video-download-mode" class="text-sm font-medium">下载内容</Label>
							<select
								id="normal-video-download-mode"
								bind:value={normalVideoForm.downloadMode}
								class="border-input bg-background ring-offset-background focus-visible:ring-ring mt-1 flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none"
							>
								<option value="video">视频</option>
								<option value="audio">仅音频</option>
								<option value="video_audio">视频和音频</option>
							</select>
							<p class="text-muted-foreground mt-1 text-xs">
								默认下载视频；支持同时或单独保存音频。
							</p>
						</div>
						{#if normalVideoForm.downloadMode === 'audio' || normalVideoForm.downloadMode === 'video_audio'}
							<div>
								<Label for="normal-video-audio-format" class="text-sm font-medium"
									>音频保存格式</Label
								>
								<select
									id="normal-video-audio-format"
									bind:value={normalVideoForm.audioFormat}
									class="border-input bg-background ring-offset-background focus-visible:ring-ring mt-1 flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none"
								>
									<option value="m4a">M4A (默认，无损封装)</option>
									<option value="mp3">MP3 (ffmpeg 转码兼容格式)</option>
									<option value="m4b">M4B (音频书/标记格式)</option>
								</select>
								<p class="text-muted-foreground mt-1 text-xs">
									若选择 MP3，将通过 ffmpeg 自动转码。
								</p>
							</div>
						{/if}
						<div>
							<VideoNameTemplateSelector
								id="normal-video-name"
								bind:value={normalVideoForm.videoName}
								placeholder={globalVideoName || '{{title}}'}
								label="视频文件名模板（可选）"
								description="留空则使用全局默认模板。"
							/>
						</div>
					</div>
				{/if}
				<div class="mt-4">
					{#if addDialogType === 'favorites'}
						<DownloadPathSelector
							id="favorite-path"
							bind:value={favoriteForm.path}
							existingPaths={allExistingPaths}
							label={favoriteForm.downloadMode === 'video_audio'
								? '视频存储位置'
								: favoriteForm.downloadMode === 'audio'
									? '音频存储位置'
									: '下载路径'}
							placeholder="请输入下载路径，例如：/path/to/download"
						/>
						{#if favoriteForm.downloadMode === 'video_audio'}
							<DownloadPathSelector
								id="favorite-audio-path"
								bind:value={favoriteForm.audioPath}
								existingPaths={allExistingPaths}
								label="音频存储位置"
								placeholder="请输入音频存储路径，例如：/path/to/audio"
							/>
						{/if}
					{:else if addDialogType === 'collections'}
						<DownloadPathSelector
							id="path"
							bind:value={collectionForm.path}
							label={collectionForm.downloadMode === 'video_audio'
								? '视频存储位置'
								: collectionForm.downloadMode === 'audio'
									? '音频存储位置'
									: '下载路径'}
							existingPaths={allExistingPaths}
							placeholder="请输入下载路径，例如：/path/to/download"
						/>
						{#if collectionForm.downloadMode === 'video_audio'}
							<DownloadPathSelector
								id="collection-audio-path"
								bind:value={collectionForm.audioPath}
								existingPaths={allExistingPaths}
								label="音频存储位置"
								placeholder="请输入音频存储路径，例如：/path/to/audio"
							/>
						{/if}
					{:else if addDialogType === 'submissions'}
						<DownloadPathSelector
							id="path"
							bind:value={submissionForm.path}
							label={submissionForm.downloadMode === 'video_audio'
								? '视频存储位置'
								: submissionForm.downloadMode === 'audio'
									? '音频存储位置'
									: '下载路径'}
							existingPaths={allExistingPaths}
							placeholder="请输入下载路径，例如：/path/to/download"
						/>
						{#if submissionForm.downloadMode === 'video_audio'}
							<DownloadPathSelector
								id="submission-audio-path"
								bind:value={submissionForm.audioPath}
								existingPaths={allExistingPaths}
								label="音频存储位置"
								placeholder="请输入音频存储路径，例如：/path/to/audio"
							/>
						{/if}
					{:else}
						<div class="space-y-4">
							<DownloadPathSelector
								id="path"
								bind:value={normalVideoForm.path}
								existingPaths={allExistingPaths}
								label={normalVideoForm.downloadMode === 'video_audio'
									? '视频存储位置'
									: normalVideoForm.downloadMode === 'audio'
										? '音频存储位置'
										: '下载路径'}
								tooltipContent={normalVideoForm.downloadMode === 'video_audio'
									? '同时下载视频和音频时，视频及相关元数据文件的保存目标目录。'
									: '视频/音频文件的保存目标目录。'}
								placeholder={normalVideoForm.downloadMode === 'video_audio'
									? '请输入视频存储路径，例如：/path/to/video'
									: '请输入下载路径，例如：/path/to/download'}
							/>
							{#if normalVideoForm.downloadMode === 'video_audio'}
								<DownloadPathSelector
									id="normal-video-audio-path"
									bind:value={normalVideoForm.audioPath}
									existingPaths={allExistingPaths}
									label="音频存储位置"
									tooltipContent="同时下载视频和音频时，音频文件的保存目标目录，可与视频路径分开存储。"
									description="可指定独立目录分开存储音频，也可选择与视频相同的目录。"
									placeholder="请输入音频存储路径，例如：/path/to/audio"
								/>
							{/if}
						</div>
					{/if}
				</div>
			</div>
			<div class="mt-6 flex justify-end gap-2">
				<Button
					variant="outline"
					onclick={() => (showAddDialog = false)}
					disabled={adding}
					class="px-4"
				>
					取消
				</Button>
				<Button onclick={handleAdd} disabled={adding} class="px-4">
					{adding ? '添加中...' : '添加'}
				</Button>
			</div>
		</Dialog.Content>
	</Dialog.Root>
</div>
