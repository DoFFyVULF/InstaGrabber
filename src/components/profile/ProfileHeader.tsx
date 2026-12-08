import { MediaImage } from "../ui/MediaImage";
import { Button } from "../ui/Button";
import { IconButton } from "../ui/IconButton";
import { Badge } from "../ui/Badge";
import { Icon } from "../../lib/icons";
import type { Profile } from "../../lib/types";
import { compactNumber, fullNumber } from "../../lib/format";

export function ProfileHeader({
  profile,
  refreshing,
  downloadLabel,
  downloadDisabled = false,
  onDownload,
  onRefresh,
  onCopyLink,
  onOpenSettings,
}: {
  profile: Profile;
  refreshing: boolean;
  downloadLabel: string;
  downloadDisabled?: boolean;
  onDownload: () => void;
  onRefresh: () => void;
  onCopyLink: () => void;
  onOpenSettings: () => void;
}) {
  const handle = `@${profile.username}`;
  // With an empty grid the empty state below carries the same explanation, so
  // the header stays quiet instead of saying it twice.
  const notice =
    profile.isPartial && profile.posts.length > 0
      ? profile.warnings?.[0] ?? null
      : null;

  return (
    <header className="phead">
      <div className="phead__main">
        <MediaImage
          url={profile.profilePicUrlHd ?? profile.profilePicUrl}
          alt={`${handle} profile photo`}
          className="phead__avatar"
          eager
          fallbackIcon="user"
        />

        <div className="phead__body">
          <div className="phead__line">
            <h2 className="phead__name">
              {profile.fullName?.trim() || profile.username}
            </h2>
            {profile.isVerified && (
              <span className="phead__verified" title="Verified account">
                <Icon name="check" size={9} strokeWidth={2.8} />
                <span className="sr-only">Verified</span>
              </span>
            )}
            {profile.isPrivate && <Badge icon="lock">Private</Badge>}
          </div>

          <p className="phead__handle">
            <span>{handle}</span>
            {profile.category && (
              <>
                <span className="phead__dot" />
                <span>{profile.category}</span>
              </>
            )}
          </p>

          {profile.biography && <p className="phead__bio">{profile.biography}</p>}

          {profile.externalUrl && (
            <a
              className="phead__link"
              href={profile.externalUrl}
              target="_blank"
              rel="noreferrer noopener"
            >
              {profile.externalUrl
                .replace(/^https?:\/\/(www\.)?/, "")
                .replace(/\/$/, "")}
              <Icon name="arrow-up-right" size={11} />
            </a>
          )}

          <dl className="phead__stats">
            <div>
              <dd>{fullNumber(profile.postsCount)}</dd>
              <dt>posts</dt>
            </div>
            <div>
              <dd>{compactNumber(profile.followers)}</dd>
              <dt>followers</dt>
            </div>
            <div>
              <dd>{compactNumber(profile.following)}</dd>
              <dt>following</dt>
            </div>
          </dl>
        </div>

        <div className="phead__actions">
          <Button
            variant="primary"
            icon="download"
            onClick={onDownload}
            disabled={downloadDisabled}
          >
            {downloadLabel}
          </Button>
          <IconButton
            icon="refresh"
            label="Reload this profile"
            variant="outline"
            loading={refreshing}
            onClick={onRefresh}
          />
          <IconButton
            icon="copy"
            label="Copy the profile link"
            variant="outline"
            onClick={onCopyLink}
          />
        </div>
      </div>

      {notice && (
        <div className="phead__notice">
          <Icon name="info" size={13} />
          <p>{notice}</p>
          {profile.isPartial && (
            <Button size="sm" variant="ghost" icon="key" onClick={onOpenSettings}>
              Add a session
            </Button>
          )}
        </div>
      )}
    </header>
  );
}
