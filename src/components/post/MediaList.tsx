import type { Post } from "../../lib/types";
import { mediaKindLabel, resolution } from "../../lib/format";
import { Icon } from "../../lib/icons";
import { IconButton } from "../ui/IconButton";
import { MediaImage } from "../ui/MediaImage";

export function MediaList({
  post,
  activeIndex,
  onSelect,
  onDownload,
}: {
  post: Post;
  activeIndex?: number;
  onSelect?: (index: number) => void;
  onDownload: (index: number) => void;
}) {
  return (
    <ul className="mlist">
      {post.media.map((media, index) => {
        const active = index === activeIndex;
        return (
          <li key={media.id} className="mlist__row" data-active={active || undefined}>
            <button
              type="button"
              className="mlist__pick"
              onClick={() => onSelect?.(index)}
              aria-label={`Show ${mediaKindLabel(media.kind).toLowerCase()} ${index + 1}`}
            >
              <MediaImage
                url={media.thumbnailUrl ?? media.url}
                alt=""
                className="mlist__thumb"
              />
              <span className="mlist__body">
                <span className="mlist__title">
                  {mediaKindLabel(media.kind)} {index + 1}
                  {media.kind === "video" && <Icon name="video" size={10} />}
                </span>
                <span className="mlist__meta">
                  {resolution(media.width, media.height)}
                </span>
              </span>
            </button>
            <IconButton
              icon="download"
              label={`Download ${mediaKindLabel(media.kind).toLowerCase()} ${index + 1}`}
              size="sm"
              onClick={() => onDownload(index)}
            />
          </li>
        );
      })}
    </ul>
  );
}
