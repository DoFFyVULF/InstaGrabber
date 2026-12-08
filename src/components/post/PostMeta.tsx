import { compactNumber, relativeDate } from "../../lib/format";
import type { Post } from "../../lib/types";
import { Icon } from "../../lib/icons";
import { MediaImage } from "../ui/MediaImage";

export function PostAuthor({ post, size = 26 }: { post: Post; size?: number }) {
  return (
    <div className="post-author">
      <MediaImage
        url={post.owner.avatarUrl}
        alt=""
        className="post-author__avatar"
        style={{ width: size, height: size }}
        eager
        fallbackIcon="user"
      />
      <div className="post-author__body">
        <span className="post-author__name">@{post.owner.username}</span>
        <span className="post-author__meta">
          {post.owner.fullName?.trim() || relativeDate(post.takenAt)}
          {post.isPinned && " · Pinned"}
        </span>
      </div>
    </div>
  );
}

export function PostStats({ post }: { post: Post }) {
  const items = [
    post.likeCount != null && {
      icon: "heart" as const,
      label: "likes",
      value: post.likeCount,
    },
    post.commentCount != null && {
      icon: "comment" as const,
      label: "comments",
      value: post.commentCount,
    },
    post.viewCount != null && {
      icon: "play" as const,
      label: "views",
      value: post.viewCount,
    },
  ].filter(Boolean) as Array<{ icon: "heart" | "comment" | "play"; label: string; value: number }>;

  if (items.length === 0) return null;

  return (
    <div className="post-stats">
      {items.map((item) => (
        <span key={item.label} className="post-stats__item">
          <Icon name={item.icon} size={12} />
          <span className="post-stats__value">{compactNumber(item.value)}</span>
          <span className="post-stats__label">{item.label}</span>
        </span>
      ))}
    </div>
  );
}
