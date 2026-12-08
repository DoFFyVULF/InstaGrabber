import type { Post } from "../../lib/types";
import { mediaKindLabel, resolution } from "../../lib/format";
import { Icon } from "../../lib/icons";
import { cn } from "../../lib/cn";
import { MediaImage } from "../ui/MediaImage";

export function MediaStage({
  post,
  index,
  onIndexChange,
  className,
}: {
  post: Post;
  index: number;
  onIndexChange: (index: number) => void;
  className?: string;
}) {
  const safeIndex = Math.max(0, Math.min(index, post.media.length - 1));
  const media = post.media[safeIndex];
  const isVideo = media?.kind === "video";

  return (
    <div className={cn("stage", className)}>
      <div className="stage__frame">
        <MediaImage
          url={media?.thumbnailUrl ?? media?.url}
          alt={post.caption?.slice(0, 90) || `Post by @${post.owner.username}`}
          fit="contain"
          eager
          fallbackIcon={isVideo ? "video" : "image"}
        />
        {isVideo && (
          <span className="stage__play" aria-hidden>
            <Icon name="play" size={16} />
          </span>
        )}
        <span className="stage__chip">
          {mediaKindLabel(media?.kind ?? "image")}
          {media ? ` · ${resolution(media.width, media.height)}` : ""}
        </span>
        {post.media.length > 1 && (
          <span className="stage__counter">
            {safeIndex + 1}/{post.media.length}
          </span>
        )}
      </div>

      {post.media.length > 1 && (
        <div className="stage__thumbs" role="tablist" aria-label="Media items">
          {post.media.map((item, itemIndex) => (
            <button
              key={item.id}
              type="button"
              role="tab"
              aria-selected={itemIndex === safeIndex}
              aria-label={`Show item ${itemIndex + 1}`}
              className="stage__thumb"
              data-active={itemIndex === safeIndex || undefined}
              onClick={() => onIndexChange(itemIndex)}
            >
              <MediaImage
                url={item.thumbnailUrl ?? item.url}
                alt=""
                className="stage__thumb-media"
                eager
              />
              {item.kind === "video" && (
                <span className="stage__thumb-play" aria-hidden>
                  <Icon name="play" size={7} />
                </span>
              )}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
