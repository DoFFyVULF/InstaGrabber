import { useMemo } from "react";

import type { Post, Profile } from "../../lib/types";
import { Button } from "../ui/Button";
import { EmptyState } from "../ui/EmptyState";
import { Segmented } from "../ui/Segmented";
import { ProfileHeader } from "./ProfileHeader";
import { PostTile } from "./PostTile";

export type PostFilter = "all" | "photos" | "reels";

const downloadLabels: Record<PostFilter, string> = {
  all: "Download all",
  photos: "Download photos",
  reels: "Download reels",
};

export interface ProfileViewProps {
  profile: Profile;
  filter: PostFilter;
  refreshing: boolean;
  loadingMore: boolean;
  selectMode: boolean;
  selected: ReadonlySet<string>;
  onFilterChange: (filter: PostFilter) => void;
  onOpenPost: (post: Post) => void;
  onDownloadPosts: (posts: Post[]) => void;
  onSelectAll: (postIds: string[]) => void;
  onClearSelection: () => void;
  onToggleSelectMode: () => void;
  onToggleSelect: (postId: string) => void;
  onRefresh: () => void;
  onCopyLink: () => void;
  onLoadMore: () => void;
  onOpenSettings: () => void;
}

export function ProfileView({
  profile,
  filter,
  refreshing,
  loadingMore,
  selectMode,
  selected,
  onFilterChange,
  onOpenPost,
  onDownloadPosts,
  onSelectAll,
  onClearSelection,
  onToggleSelectMode,
  onToggleSelect,
  onRefresh,
  onCopyLink,
  onLoadMore,
  onOpenSettings,
}: ProfileViewProps) {
  const photos = useMemo(
    () => profile.posts.filter((post) => post.postType === "image").length,
    [profile.posts],
  );
  const reels = useMemo(
    () =>
      profile.posts.filter(
        (post) => post.postType === "reel" || post.postType === "video",
      ).length,
    [profile.posts],
  );

  const filtered = useMemo(() => {
    if (filter === "photos") {
      return profile.posts.filter((post) => post.postType === "image");
    }
    if (filter === "reels") {
      return profile.posts.filter(
        (post) => post.postType === "reel" || post.postType === "video",
      );
    }
    return profile.posts;
  }, [filter, profile.posts]);

  const allVisibleSelected =
    filtered.length > 0 &&
    filtered.every((post) => selected.has(post.id)) &&
    selected.size > 0;

  const empty = profile.posts.length === 0;

  return (
    <div className="profile">
      <ProfileHeader
        profile={profile}
        refreshing={refreshing}
        downloadLabel={downloadLabels[filter]}
        downloadDisabled={filtered.length === 0}
        onDownload={() => onDownloadPosts(filtered)}
        onRefresh={onRefresh}
        onCopyLink={onCopyLink}
        onOpenSettings={onOpenSettings}
      />

      {!empty && (
        <div className="profile__bar">
          <Segmented
            label="Filter posts"
            value={filter}
            onChange={onFilterChange}
            options={[
              { value: "all", label: "All", count: profile.posts.length },
              { value: "photos", label: "Photos", count: photos },
              { value: "reels", label: "Reels", count: reels },
            ]}
          />

          <div className="profile__bar-right">
            {selectMode ? (
              <>
                <span className="profile__count">
                  {selected.size} selected
                </span>
                <Button
                  size="sm"
                  variant="ghost"
                  onClick={
                    allVisibleSelected
                      ? onClearSelection
                      : () => onSelectAll(filtered.map((post) => post.id))
                  }
                >
                  {allVisibleSelected ? "Deselect all" : "Select all"}
                </Button>
                <Button
                  size="sm"
                  variant="primary"
                  icon="download"
                  disabled={selected.size === 0}
                  onClick={() => {
                    const posts = filtered.filter((post) => selected.has(post.id));
                    if (posts.length > 0) onDownloadPosts(posts);
                  }}
                >
                  Download
                </Button>
                <Button size="sm" variant="ghost" onClick={onToggleSelectMode}>
                  Done
                </Button>
              </>
            ) : (
              <>
                <span className="profile__count">
                  {filtered.length} {filtered.length === 1 ? "post" : "posts"}
                </span>
                <Button
                  size="sm"
                  variant="ghost"
                  icon="check-circle"
                  onClick={onToggleSelectMode}
                  disabled={filtered.length === 0}
                >
                  Select
                </Button>
              </>
            )}
          </div>
        </div>
      )}

      {empty ? (
        profile.isPartial ? (
          <EmptyState
            icon="lock"
            title="Instagram sent the profile without its grid"
            message={
              profile.warnings?.[0] ??
              "Signed-out requests get the header only. A session cookie loads the posts."
            }
            action={{
              label: "Add a session",
              icon: "key",
              onClick: onOpenSettings,
            }}
          >
            <Button
              variant="ghost"
              size="sm"
              icon="refresh"
              loading={refreshing}
              onClick={onRefresh}
            >
              Try again
            </Button>
          </EmptyState>
        ) : (
          <EmptyState
            icon="image"
            title="This account has no posts"
            message="Instagram reports an empty grid for this profile."
            action={{ label: "Reload", icon: "refresh", onClick: onRefresh }}
          />
        )
      ) : filtered.length === 0 ? (
        <EmptyState
          icon={filter === "reels" ? "video" : "image"}
          title={
            filter === "reels"
              ? "No reels in the loaded grid"
              : "No photos in the loaded grid"
          }
          message="This profile has posts, just not of this kind in the part Instagram returned."
          action={{
            label: "Show all posts",
            onClick: () => onFilterChange("all"),
          }}
        />
      ) : (
        <div className="pgrid" data-selecting={selectMode || undefined}>
          {filtered.map((post, index) => (
            <PostTile
              key={post.id}
              post={post}
              index={index}
              selecting={selectMode}
              selected={selected.has(post.id)}
              onOpen={onOpenPost}
              onToggleSelect={onToggleSelect}
              onQuickDownload={(target) => onDownloadPosts([target])}
            />
          ))}
        </div>
      )}

      {profile.postsPage.hasMore && filtered.length > 0 && (
        <div className="profile__more">
          <Button
            variant="secondary"
            loading={loadingMore}
            onClick={onLoadMore}
          >
            {loadingMore ? "Loading posts" : "Load more posts"}
          </Button>
        </div>
      )}
    </div>
  );
}
