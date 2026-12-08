import { useMemo } from "react";

import { clearFinished, isActive, useDownloads } from "../../lib/downloads";
import { copyText } from "../../lib/clipboard";
import { formatBytes } from "../../lib/format";
import { useToast } from "../../hooks/useToasts";
import { Button } from "../ui/Button";
import { EmptyState } from "../ui/EmptyState";
import { DownloadJobCard, HistoryRow } from "./DownloadJobCard";

export function DownloadsView({ onBrowse }: { onBrowse: () => void }) {
  const { jobs } = useDownloads();
  const toast = useToast();

  const active = useMemo(() => jobs.filter(isActive), [jobs]);
  const finished = useMemo(() => jobs.filter((job) => !isActive(job)), [jobs]);
  const savedBytes = useMemo(
    () =>
      finished.reduce(
        (sum, job) => sum + (job.status === "completed" ? job.totalBytes : 0),
        0,
      ),
    [finished],
  );

  async function copyPath(directory: string | undefined) {
    if (!directory) return;
    const ok = await copyText(directory);
    toast(
      ok
        ? { tone: "success", title: "Folder path copied", message: directory }
        : { tone: "error", title: "Couldn't copy the path" },
    );
  }

  return (
    <div className="view">
      <div className="view__toolbar">
        <p className="view__sub">
          {jobs.length === 0
            ? "Nothing has been downloaded yet."
            : active.length > 0
              ? `${active.length} running, ${finished.length} finished`
              : `${finished.length} finished, ${formatBytes(savedBytes)} saved`}
        </p>
        <Button
          variant="ghost"
          size="sm"
          icon="trash"
          disabled={finished.length === 0}
          onClick={() => clearFinished()}
        >
          Clear history
        </Button>
      </div>

      {jobs.length === 0 ? (
        <EmptyState
          icon="download"
          title="No downloads yet"
          message="Pick a post, a selection, or a whole grid. Transfers keep running while you browse."
          action={{ label: "Open the library", icon: "layers", onClick: onBrowse }}
        />
      ) : (
        <div className="dl">
          {active.length > 0 && (
            <section className="dl__section" aria-labelledby="dl-active">
              <h3 className="dl__section-title" id="dl-active">
                In progress
                <span className="dl__count">{active.length}</span>
              </h3>
              <div className="dl__jobs">
                {active.map((job) => (
                  <DownloadJobCard key={job.id} job={job} />
                ))}
              </div>
            </section>
          )}

          {finished.length > 0 && (
            <section className="dl__section" aria-labelledby="dl-history">
              <h3 className="dl__section-title" id="dl-history">
                History
                <span className="dl__count">{finished.length}</span>
              </h3>
              <div className="history-list">
                {finished.map((job) => (
                  <HistoryRow
                    key={job.id}
                    job={job}
                    onCopyPath={() => void copyPath(job.directory)}
                  />
                ))}
              </div>
            </section>
          )}
        </div>
      )}
    </div>
  );
}
