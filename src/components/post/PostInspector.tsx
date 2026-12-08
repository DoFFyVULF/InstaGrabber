import { motion } from "motion/react";
import { useEffect, useRef, useState } from "react";

import type { Post } from "../../lib/types";
import { shortcodeLabel } from "../../lib/format";
import { IconButton } from "../ui/IconButton";
import { MediaStage } from "./MediaStage";
import { PostDetail } from "./PostDetail";

/**
 * Side panel used while browsing a grid. It stays out of the way of the sheet:
 * one post, its media, and the two actions that matter.
 */
export function PostInspector({
  post,
  onClose,
  onDownload,
  onCopyLink,
}: {
  post: Post | null;
  onClose: () => void;
  onDownload: (post: Post, mediaIndex?: number) => void;
  onCopyLink: (post: Post) => void;
}) {
  const [index, setIndex] = useState(0);
  const panelRef = useRef<HTMLElement>(null);

  useEffect(() => {
    setIndex(0);
  }, [post?.id]);

  // Move focus to the panel itself so Tab continues inside it, without
  // putting a focus ring on the close button the user did not press.
  useEffect(() => {
    if (!post) return;
    const timer = window.setTimeout(() => panelRef.current?.focus(), 40);
    return () => window.clearTimeout(timer);
  }, [post]);

  if (!post) return null;

  return (
    <motion.aside
      ref={panelRef}
      className="inspector"
      tabIndex={-1}
      aria-label="Post preview"
      initial={{ x: 28, opacity: 0 }}
      animate={{ x: 0, opacity: 1 }}
      exit={{ x: 28, opacity: 0 }}
      transition={{ type: "spring", stiffness: 380, damping: 40 }}
    >
      <header className="inspector__bar">
        <span className="inspector__code">{shortcodeLabel(post.shortcode)}</span>
        <IconButton icon="x" label="Close the preview" size="sm" onClick={onClose} />
      </header>

      <div className="inspector__scroll">
        <MediaStage post={post} index={index} onIndexChange={setIndex} />
        <PostDetail
          post={post}
          index={index}
          onSelectMedia={setIndex}
          onDownload={onDownload}
          onCopyLink={onCopyLink}
        />
      </div>
    </motion.aside>
  );
}
