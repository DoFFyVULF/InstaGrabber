import { useState } from "react";

import { relativeDate } from "../../lib/format";
import type { Post } from "../../lib/types";
import { Icon } from "../../lib/icons";
import { Button } from "../ui/Button";
import { IconButton } from "../ui/IconButton";
import { MediaList } from "./MediaList";
import { PostAuthor, PostStats } from "./PostMeta";

/**
 * Everything about a post except the stage: shared by the full page and the
 * side panel so the two never drift apart.
 */
export function PostDetail({
  post,
  index,
  onSelectMedia,
  onDownload,
  onCopyLink,
}: {
  post: Post;
  index: number;
  onSelectMedia: (index: number) => void;
  onDownload: (post: Post, mediaIndex?: number) => void;
  onCopyLink: (post: Post) => void;
}) {
  const [expanded, setExpanded] = useState(false);
  const count = post.media.length;
  const caption = post.caption ?? "";
  const canExpand = caption.length > 160;

  return (
    <div className="pdetail">
      <div className="pdetail__author">
        <PostAuthor post={post} size={30} />
        <span className="pdetail__date">{relativeDate(post.takenAt)}</span>
      </div>

      <PostStats post={post} />

      {caption && (
        <div className="pdetail__caption" data-expanded={expanded || undefined}>
          <p>{caption}</p>
          {canExpand && (
            <button
              type="button"
              className="pdetail__more"
              onClick={() => setExpanded((value) => !value)}
            >
              {expanded ? "Show less" : "Show more"}
            </button>
          )}
        </div>
      )}

      {post.warnings?.[0] && (
        <p className="pdetail__warning">
          <Icon name="info" size={12} />
          {post.warnings[0]}
        </p>
      )}

      <div className="pdetail__media">
        <div className="pdetail__label">
          <span>Media</span>
          <span className="pdetail__label-count">
            {count} {count === 1 ? "item" : "items"}
          </span>
        </div>
        <MediaList
          post={post}
          activeIndex={index}
          onSelect={onSelectMedia}
          onDownload={(target) => onDownload(post, target)}
        />
      </div>

      <div className="pdetail__actions">
        <Button
          variant="primary"
          icon="download"
          full
          onClick={() => onDownload(post)}
        >
          {count > 1 ? `Download all ${count} items` : "Download"}
        </Button>
        <IconButton
          icon="copy"
          label="Copy the post link"
          variant="outline"
          onClick={() => onCopyLink(post)}
        />
      </div>

      <p className="pdetail__note">
        Saved at the largest rendition Instagram returns.
      </p>
    </div>
  );
}
