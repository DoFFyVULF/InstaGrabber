import { useSyncExternalStore } from "react";

import { ipc } from "./ipc";
import type { DownloadBatchRequest, DownloadEvent, DownloadItem } from "./types";

export type TaskStatus =
  | "queued"
  | "downloading"
  | "done"
  | "failed"
  | "cancelled";

export interface DownloadTask {
  mediaId: string;
  fileName: string;
  status: TaskStatus;
  downloadedBytes: number;
  totalBytes?: number;
  percent?: number;
  path?: string;
  error?: string;
  code?: string;
}

export type JobStatus =
  | "starting"
  | "running"
  | "completed"
  | "cancelled"
  | "failed";

export interface DownloadJob {
  id: string;
  title: string;
  subtitle?: string;
  username?: string;
  startedAt: number;
  finishedAt?: number;
  status: JobStatus;
  cancelling: boolean;
  totalItems: number;
  completed: number;
  failed: number;
  cancelled: number;
  totalBytes: number;
  directory?: string;
  tasks: DownloadTask[];
  error?: string;
}

export interface DownloadsSnapshot {
  jobs: DownloadJob[];
  version: number;
}

const HISTORY_KEY = "instagrabber.downloadHistory.v1";
const MAX_HISTORY = 24;

let jobs: DownloadJob[] = loadHistory();
let snapshot: DownloadsSnapshot = { jobs: [...jobs], version: 0 };
const listeners = new Set<() => void>();
let frame: number | null = null;

function loadHistory(): DownloadJob[] {
  try {
    const raw = localStorage.getItem(HISTORY_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) return [];
    return (parsed as DownloadJob[])
      .filter(
        (job) =>
          job &&
          typeof job.id === "string" &&
          (job.status === "completed" ||
            job.status === "failed" ||
            job.status === "cancelled"),
      )
      .slice(0, MAX_HISTORY);
  } catch {
    return [];
  }
}

function persistHistory() {
  try {
    const history = jobs
      .filter((job) => job.status !== "starting" && job.status !== "running")
      .slice(0, MAX_HISTORY)
      .map((job) => ({
        ...job,
        tasks: job.tasks.slice(0, 40),
        cancelling: false,
      }));
    localStorage.setItem(HISTORY_KEY, JSON.stringify(history));
  } catch {
    /* ignore quota/availability issues */
  }
}

function scheduleNotify() {
  if (frame !== null) return;
  frame = requestAnimationFrame(() => {
    frame = null;
    snapshot = { jobs: [...jobs], version: snapshot.version + 1 };
    persistHistory();
    listeners.forEach((listener) => listener());
  });
}

function findJob(jobId: string): DownloadJob | undefined {
  return jobs.find((job) => job.id === jobId);
}

function findTask(job: DownloadJob, mediaId: string, taskId?: string) {
  return (
    job.tasks.find((task) => task.mediaId === mediaId) ??
    job.tasks.find((task) => task.mediaId === taskId)
  );
}

function applyEvent(jobId: string, event: DownloadEvent) {
  if (event.jobId !== jobId) return;
  const job = findJob(jobId);
  if (!job) return;

  switch (event.type) {
    case "batchStarted":
      job.status = "running";
      job.totalItems = event.totalItems;
      break;
    case "itemStarted": {
      const task = findTask(job, event.mediaId, event.taskId);
      if (task) {
        task.status = "downloading";
        task.fileName = event.fileName || task.fileName;
        if (event.totalBytes) task.totalBytes = event.totalBytes;
      }
      break;
    }
    case "itemProgress": {
      const task = findTask(job, event.mediaId, event.taskId);
      if (task) {
        task.status = "downloading";
        task.downloadedBytes = event.downloadedBytes;
        if (event.totalBytes) task.totalBytes = event.totalBytes;
        if (event.percent != null) task.percent = event.percent;
      }
      break;
    }
    case "itemCompleted": {
      const task = findTask(job, event.mediaId, event.taskId);
      if (task) {
        task.status = "done";
        task.path = event.path;
        task.downloadedBytes = event.bytes;
        task.totalBytes = event.bytes;
        task.percent = 100;
      }
      break;
    }
    case "itemFailed": {
      const task = findTask(job, event.mediaId, event.taskId);
      if (task) {
        task.status = "failed";
        task.error = event.error;
        task.code = event.code;
      }
      break;
    }
    case "itemCancelled": {
      const task = findTask(job, event.mediaId, event.taskId);
      if (task) task.status = "cancelled";
      break;
    }
    case "batchCompleted": {
      job.status = event.wasCancelled
        ? "cancelled"
        : event.completed === 0 && event.failed > 0
          ? "failed"
          : "completed";
      job.completed = event.completed;
      job.failed = event.failed;
      job.cancelled = event.cancelled;
      job.totalBytes = event.totalBytes;
      job.directory = event.directory;
      job.finishedAt = Date.now();
      job.cancelling = false;
      job.tasks.forEach((task) => {
        if (task.status === "queued" || task.status === "downloading") {
          task.status = event.wasCancelled ? "cancelled" : "done";
        }
      });
      break;
    }
  }

  scheduleNotify();
}

export interface StartBatchMeta {
  title: string;
  subtitle?: string;
  username?: string;
}

/** Starts a batch and tracks it. The job id is generated here so the UI can
 * render an optimistic card before the backend responds. */
export function startBatch(
  request: Omit<DownloadBatchRequest, "jobId">,
  meta: StartBatchMeta,
): string {
  const jobId = `job-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
  const tasks: DownloadTask[] = request.items.map((item, index) => ({
    mediaId: item.mediaId ?? `${jobId}:${index}`,
    fileName: guessTaskName(item, index),
    status: "queued",
    downloadedBytes: 0,
  }));

  jobs = [
    {
      id: jobId,
      title: meta.title,
      subtitle: meta.subtitle,
      username: meta.username,
      startedAt: Date.now(),
      status: "starting",
      cancelling: false,
      totalItems: request.items.length,
      completed: 0,
      failed: 0,
      cancelled: 0,
      totalBytes: 0,
      tasks,
    },
    ...jobs,
  ];
  scheduleNotify();

  ipc
    .startDownload({ ...request, jobId }, (event) => applyEvent(jobId, event))
    .catch((cause: unknown) => {
      const job = findJob(jobId);
      if (!job) return;
      job.status = "failed";
      job.error = cause instanceof Error ? cause.message : String(cause);
      job.finishedAt = Date.now();
      scheduleNotify();
    });

  return jobId;
}

function guessTaskName(item: DownloadItem, index: number): string {
  const user = item.username?.replace(/[^\w.-]+/g, "_") || "instagram";
  const code = item.shortcode?.replace(/[^\w-]+/g, "") || "media";
  const pos = String((item.index ?? index) + 1).padStart(2, "0");
  return `${user}_${code}_${pos}.${item.kind === "video" ? "mp4" : "jpg"}`;
}

export async function cancelBatch(jobId: string): Promise<boolean> {
  const job = findJob(jobId);
  if (job) {
    job.cancelling = true;
    scheduleNotify();
  }
  try {
    const cancelled = await ipc.cancelDownload(jobId);
    if (!cancelled && job) {
      job.cancelling = false;
    }
    return cancelled;
  } catch {
    if (job) job.cancelling = false;
    return false;
  }
}

export function clearFinished() {
  jobs = jobs.filter(
    (job) => job.status === "starting" || job.status === "running",
  );
  scheduleNotify();
}

export function removeJob(jobId: string) {
  jobs = jobs.filter((job) => job.id !== jobId);
  scheduleNotify();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function getSnapshot(): DownloadsSnapshot {
  return snapshot;
}

export function useDownloads(): DownloadsSnapshot {
  return useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
}

/* Derived view helpers ---------------------------------------------------- */

export function isActive(job: DownloadJob): boolean {
  return job.status === "starting" || job.status === "running";
}

export function jobPercent(job: DownloadJob): number {
  if (!job.totalItems) return 0;
  let units = 0;
  for (const task of job.tasks) {
    if (task.status === "done" || task.status === "failed") units += 1;
    else if (task.status === "cancelled") units += 1;
    else if (task.status === "downloading") {
      units += task.percent != null ? task.percent / 100 : 0.18;
    }
  }
  return Math.min(100, Math.max(0, (units / job.totalItems) * 100));
}

export function jobLiveCounts(job: DownloadJob) {
  let done = 0;
  let failed = 0;
  let cancelled = 0;
  for (const task of job.tasks) {
    if (task.status === "done") done += 1;
    else if (task.status === "failed") failed += 1;
    else if (task.status === "cancelled") cancelled += 1;
  }
  return { done, failed, cancelled };
}

export function jobDownloadedBytes(job: DownloadJob): number {
  return job.tasks.reduce((sum, task) => sum + task.downloadedBytes, 0);
}
