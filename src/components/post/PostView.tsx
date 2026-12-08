import { useEffect, useState } from "react";

import { shortcodeLabel } from "../../lib/format";
import type { Post } from "../../lib/types";
import { Icon } from "../../lib/icons";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { MediaStage } from "./MediaStage";
import { PostDetail } from "./PostDetail";

export function PostView({
  post,
  onDownload,
  onCopyLink,
  onBack,
}: {
  post: Post;
  onDownload: (post: Post, mediaIndex?: number) => void;
  onCopyLink: (post: Post) => void;
  onBack: () => void;
}) {
  const [index, setIndex] = useState(0);

  useEffect(() => {
    setIndex(0);
  }, [post.id]);

  return (
    <div className="postpage">
      <div className="postpage__bar">
        <Button variant="ghost" size="sm" icon="arrow-left" onClick={onBack}>
          Library
        </Button>
        <span className="postpage__crumb">
          <Icon name="chevron-right" size={11} />
          <span className="postpage__code">{shortcodeLabel(post.shortcode)}</span>
        </span>
        {post.isPartial && <Badge tone="warning">Preview</Badge>}
      </div>

      <div className="postpage__body">
        <div className="postpage__stage">
          <MediaStage post={post} index={index} onIndexChange={setIndex} />
        </div>
        <aside className="postpage__aside" aria-label="Post details">
          <PostDetail
            post={post}
            index={index}
            onSelectMedia={setIndex}
            onDownload={onDownload}
            onCopyLink={onCopyLink}
          />
        </aside>
      </div>
    </div>
  );
}
