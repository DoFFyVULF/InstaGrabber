import { useMemo, useState } from "react";

import {
  cancelBatch,
  jobDownloadedBytes,
  jobLiveCounts,
  jobPercent,
  removeJob,
  type DownloadJob,
} from "../../lib/downloads";
import { formatBytes, formatClock, pathTail } from "../../lib/format";
import { Icon, type IconName } from "../../lib/icons";
import { Button } from "../ui/Button";
import { IconButton } from "../ui/IconButton";
import { ProgressBar } from "../ui/ProgressBar";
import { Spinner } from "../ui/Spinner";

const statusIcon: Record<DownloadJob["status"], IconName> = {
  starting: "clock",
  running: "download",
  completed: "check",
  cancelled: "x",
  failed: "alert",
};

export function DownloadJobCard({ job }: { job: DownloadJob }) {
  const [expanded, setExpanded] = useState(false);
  const counts = jobLiveCounts(job);
  const percent = jobPercent(job);
  const bytes = jobDownloadedBytes(job);
  const active = job.status === "starting" || job.status === "running";
  const failedTasks = useMemo(
    () => job.tasks.filter((task) => task.status === "failed"),
    [job.tasks],
  );
  const visibleTasks = expanded ? job.tasks : job.tasks.slice(0, 3);

  return (
    <article className="job" data-status={job.status}>
      <header className="job__head">
        <span className="job__state" data-status={job.status}>
          {active ? (
            <Spinner size={12} />
          ) : (
            <Icon name={statusIcon[job.status]} size={12} />
          )}
        </span>

        <div className="job__titles">
          <p className="job__title">
            {job.title}
            {job.failed > 0 && job.status !== "failed" && (
              <span className="job__failed">{job.failed} failed</span>
            )}
          </p>
          <p className="job__sub">
            {job.subtitle ?? "Download"}
            <span className="job__dot" />
            {formatClock(job.startedAt)}
          </p>
        </div>

        <span className="job__value">
          {active ? `${Math.round(percent)}%` : `${job.completed}/${job.totalItems}`}
        </span>

        {active ? (
          <IconButton
            icon="stop"
            label={job.cancelling ? "Cancelling" : "Cancel this download"}
            size="sm"
            variant="outline"
            loading={job.cancelling}
            onClick={() => void cancelBatch(job.id)}
          />
        ) : (
          <IconButton
            icon="x"
            label="Remove from history"
            size="sm"
            onClick={() => removeJob(job.id)}
          />
        )}
      </header>

      <ProgressBar
        value={percent}
        indeterminate={job.status === "starting"}
        tone={
          job.status === "failed"
            ? "danger"
            : job.status === "completed"
              ? "success"
              : "ice"
        }
        label={`Download progress for ${job.title}`}
      />

      <div className="job__meta">
        <span>
          {counts.done + counts.failed + counts.cancelled} of {job.totalItems}
        </span>
        <span className="job__dot" />
        <span className="job__num">{formatBytes(bytes)}</span>
        {job.directory && (
          <>
            <span className="job__dot" />
            <span className="job__num t-truncate" title={job.directory}>
              {pathTail(job.directory, 2)}
            </span>
          </>
        )}
        {job.tasks.length > 3 && (
          <button
            type="button"
            className="job__expand"
            onClick={() => setExpanded((value) => !value)}
          >
            {expanded ? "Hide items" : `Show ${job.tasks.length} items`}
            <Icon name={expanded ? "chevron-down" : "chevron-right"} size={10} />
          </button>
        )}
      </div>

      <div className="job__tasks">
        {visibleTasks.map((task) => (
          <div key={task.mediaId} className="task" data-status={task.status}>
            <span className="task__state">
              {task.status === "downloading" ? (
                <Spinner size={8} />
              ) : task.status === "done" ? (
                <Icon name="check" size={9} />
              ) : task.status === "failed" ? (
                <Icon name="x" size={9} />
              ) : task.status === "cancelled" ? (
                <Icon name="minus" size={9} />
              ) : (
                <span className="task__queued" />
              )}
            </span>
            <span className="task__name" title={task.fileName}>
              {task.fileName}
            </span>
            <span className="task__value">
              {task.status === "downloading"
                ? `${Math.round(task.percent ?? 0)}%`
                : task.status === "done"
                  ? formatBytes(task.downloadedBytes)
                  : task.status === "failed"
                    ? "failed"
                    : task.status === "cancelled"
                      ? "cancelled"
                      : "queued"}
            </span>
          </div>
        ))}
        {failedTasks[0] && (
          <p className="job__error" title={failedTasks[0].error}>
            {failedTasks[0].error}
          </p>
        )}
        {job.error && <p className="job__error">{job.error}</p>}
      </div>
    </article>
  );
}

export function HistoryRow({
  job,
  onCopyPath,
}: {
  job: DownloadJob;
  onCopyPath: () => void;
}) {
  const ok = job.status === "completed";
  return (
    <div className="history" data-status={job.status}>
      <span className="history__icon">
        <Icon
          name={ok ? "check" : job.status === "cancelled" ? "x" : "alert"}
          size={11}
        />
      </span>
      <div className="history__body">
        <p className="history__title">{job.title}</p>
        <p className="history__path" title={job.directory}>
          {job.directory ? pathTail(job.directory, 3) : job.error ?? "No folder"}
        </p>
      </div>
      <span className="history__meta">
        {ok ? `${job.completed} saved` : job.status}
        {job.totalBytes > 0 && (
          <>
            <span className="job__dot" />
            {formatBytes(job.totalBytes)}
          </>
        )}
      </span>
      <Button
        size="sm"
        variant="ghost"
        icon="folder"
        disabled={!job.directory}
        onClick={onCopyPath}
      >
        Path
      </Button>
      <IconButton
        icon="x"
        label="Remove from history"
        size="sm"
        onClick={() => removeJob(job.id)}
      />
    </div>
  );
}
