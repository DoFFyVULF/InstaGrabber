import { memo } from "react";

import type { Post } from "../../lib/types";
import { Icon } from "../../lib/icons";
import { postTypeLabel } from "../../lib/format";
import { MediaImage } from "../ui/MediaImage";

function kindIcon(post: Post) {
  if (post.postType === "video" || post.postType === "reel") return "video" as const;
  if (post.postType === "carousel") return "carousel" as const;
  return null;
}

interface PostTileProps {
  post: Post;
  index: number;
  selecting: boolean;
  selected: boolean;
  onOpen: (post: Post) => void;
  onToggleSelect: (postId: string) => void;
  onQuickDownload: (post: Post) => void;
}

function PostTileBase({
  post,
  index,
  selecting,
  selected,
  onOpen,
  onToggleSelect,
  onQuickDownload,
}: PostTileProps) {
  const media = post.media[0];
  const thumbnail = post.thumbnailUrl ?? media?.url;
  const kind = kindIcon(post);
  const label = postTypeLabel(post.postType);

  return (
    <div
      className="tile"
      data-selected={selected || undefined}
      data-selecting={selecting || undefined}
      style={{ ["--i" as string]: Math.min(index, 15) }}
    >
      <button
        type="button"
        className="tile__open"
        aria-label={
          selecting
            ? `${selected ? "Deselect" : "Select"} ${label.toLowerCase()} ${post.shortcode}`
            : `Open ${label.toLowerCase()} ${post.shortcode}`
        }
        aria-pressed={selecting ? selected : undefined}
        onClick={() => (selecting ? onToggleSelect(post.id) : onOpen(post))}
      >
        <MediaImage
          url={thumbnail}
          alt={
            post.caption?.slice(0, 80) ||
            `${label} by @${post.owner.username}`
          }
          className="tile__media"
          fallbackIcon={kind ?? "image"}
        />

        {kind && (
          <span className="tile__kind" aria-hidden>
            <Icon name={kind} size={10} />
            {post.postType === "carousel" ? post.media.length : null}
          </span>
        )}

        {selecting && (
          <span className="tile__check" data-on={selected || undefined} aria-hidden>
            <Icon name="check" size={11} strokeWidth={2.4} />
          </span>
        )}
      </button>

      {!selecting && (
        <button
          type="button"
          className="tile__save"
          aria-label={`Download ${label.toLowerCase()} ${post.shortcode}`}
          title="Download this post"
          onClick={() => onQuickDownload(post)}
        >
          <Icon name="download" size={13} />
        </button>
      )}
    </div>
  );
}

export const PostTile = memo(PostTileBase);
