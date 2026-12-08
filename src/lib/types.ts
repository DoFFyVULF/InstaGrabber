export type DataSource =
  | "webProfileInfo"
  | "profilePage"
  | "profileEmbed"
  | "feed"
  | "postPage"
  | "postEmbed"
  | "oEmbed"
  | "openGraph";

export type PostType = "image" | "video" | "carousel" | "reel";
export type MediaKind = "image" | "video";

export interface BioLink {
  url: string;
  title?: string;
}

export interface MediaCandidate {
  url: string;
  width: number;
  height: number;
}

export interface MediaItem {
  id: string;
  kind: MediaKind;
  width: number;
  height: number;
  /** Highest-resolution rendition Instagram exposes. */
  url: string;
  candidates?: MediaCandidate[];
  thumbnailUrl?: string;
}

export interface PostAuthor {
  id?: string;
  username: string;
  fullName?: string;
  avatarUrl?: string;
}

export interface Post {
  id: string;
  shortcode: string;
  permalink: string;
  postType: PostType;
  caption?: string;
  takenAt?: string;
  likeCount?: number;
  commentCount?: number;
  viewCount?: number;
  owner: PostAuthor;
  media: MediaItem[];
  thumbnailUrl?: string;
  isPinned: boolean;
  /** Only a reduced public preview was available. */
  isPartial: boolean;
  warnings?: string[];
}

export interface PageInfo {
  hasMore: boolean;
  endCursor?: string;
}

export interface PostsPage {
  posts: Post[];
  pageInfo: PageInfo;
}

export interface Profile {
  id: string;
  username: string;
  fullName?: string;
  biography: string;
  profilePicUrl?: string;
  profilePicUrlHd?: string;
  followers: number;
  following: number;
  postsCount: number;
  isVerified: boolean;
  isPrivate: boolean;
  isBusiness: boolean;
  category?: string;
  externalUrl?: string;
  bioLinks?: BioLink[];
  posts: Post[];
  postsPage: PageInfo;
  source: DataSource;
  fetchedAt: string;
  isPartial: boolean;
  warnings?: string[];
}

export type InstagramRef =
  | { kind: "profile"; username: string }
  | { kind: "post"; shortcode: string; mediaIndex?: number };

export interface ResolvedInput {
  input: string;
  target: InstagramRef;
  canonicalUrl: string;
}

export type FetchedTarget =
  | { kind: "profile"; data: Profile }
  | { kind: "post"; data: Post };

export interface CachedMedia {
  path: string;
  contentType: string;
  bytes: number;
  fromCache: boolean;
}

export interface CacheStats {
  files: number;
  bytes: number;
  removedFiles: number;
  removedBytes: number;
}

export interface ClearCacheResult {
  media: CacheStats;
  metadataCleared: boolean;
}

export interface DownloadItem {
  mediaId?: string;
  url: string;
  kind: MediaKind;
  width?: number;
  height?: number;
  index?: number;
  shortcode?: string;
  username?: string;
}

export interface DownloadBatchRequest {
  jobId?: string;
  items: DownloadItem[];
  directory?: string;
  username?: string;
  shortcode?: string;
  groupByPost?: boolean;
  concurrency?: number;
}

export interface DownloadFailure {
  mediaId: string;
  code: string;
  error: string;
}

export type DownloadEvent =
  | { type: "batchStarted"; jobId: string; totalItems: number }
  | {
      type: "itemStarted";
      jobId: string;
      taskId: string;
      mediaId: string;
      fileName: string;
      totalBytes?: number;
    }
  | {
      type: "itemProgress";
      jobId: string;
      taskId: string;
      mediaId: string;
      downloadedBytes: number;
      totalBytes?: number;
      percent?: number;
    }
  | {
      type: "itemCompleted";
      jobId: string;
      taskId: string;
      mediaId: string;
      path: string;
      bytes: number;
    }
  | {
      type: "itemFailed";
      jobId: string;
      taskId: string;
      mediaId: string;
      code: string;
      error: string;
    }
  | { type: "itemCancelled"; jobId: string; taskId: string; mediaId: string }
  | {
      type: "batchCompleted";
      jobId: string;
      total: number;
      completed: number;
      failed: number;
      cancelled: number;
      totalBytes: number;
      directory: string;
      wasCancelled: boolean;
      errors: DownloadFailure[];
    };

export interface SettingsView {
  downloadDir: string;
  defaultDownloadDir: string;
  downloadConcurrency: number;
  mediaCacheMaxMb: number;
}

export interface SettingsPatch {
  downloadDir?: string;
  resetDownloadDir?: boolean;
  downloadConcurrency?: number;
  mediaCacheMaxMb?: number;
}

export interface SettingsUpdateResult {
  settings: SettingsView;
  restartRequired: boolean;
}

export interface SessionStatus {
  configured: boolean;
}

export interface ActiveDownload {
  jobId: string;
  totalItems: number;
  startedAt: string;
}

export interface AppInfo {
  name: string;
  version: string;
  tauriVersion: string;
  platform: string;
}

/** Stable error payload returned by every command. */
export interface CommandError {
  code: string;
  message: string;
  retryable: boolean;
  retryAfterMs?: number;
}
