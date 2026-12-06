<script lang="ts">
	import { Label } from '$lib/components/ui/label/index.js';
	import type { AudioFormat, NormalVideoDownloadMode } from '$lib/types';

	interface Props {
		id: string;
		mode?: NormalVideoDownloadMode;
		audioFormat?: AudioFormat;
		onModeChange?: (mode: NormalVideoDownloadMode) => void;
		onAudioFormatChange?: (format: AudioFormat) => void;
	}

	let {
		id,
		mode = $bindable('video'),
		audioFormat = $bindable('m4a'),
		onModeChange,
		onAudioFormatChange
	}: Props = $props();
</script>

<div class="space-y-4">
	<div>
		<Label for={`${id}-mode`} class="text-sm font-medium">下载内容</Label>
		<select
			id={`${id}-mode`}
			bind:value={mode}
			onchange={() => onModeChange?.(mode)}
			class="border-input bg-background ring-offset-background focus-visible:ring-ring mt-1 flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none"
		>
			<option value="video">视频</option>
			<option value="audio">仅音频</option>
			<option value="video_audio">视频和音频</option>
		</select>
		<p class="text-muted-foreground mt-1 text-xs">默认下载视频；支持仅下载音频或同时保存音频。</p>
	</div>

	{#if mode === 'audio' || mode === 'video_audio'}
		<div>
			<Label for={`${id}-format`} class="text-sm font-medium">音频保存格式</Label>
			<select
				id={`${id}-format`}
				bind:value={audioFormat}
				onchange={() => onAudioFormatChange?.(audioFormat)}
				class="border-input bg-background ring-offset-background focus-visible:ring-ring mt-1 flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none"
			>
				<option value="m4a">M4A (默认，无损封装)</option>
				<option value="mp3">MP3 (ffmpeg 转码兼容格式)</option>
				<option value="m4b">M4B (音频书/标记格式)</option>
			</select>
			<p class="text-muted-foreground mt-1 text-xs">若选择 MP3，将通过 ffmpeg 自动转码。</p>
		</div>
	{/if}
</div>
