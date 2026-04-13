import { useState, useEffect, useCallback, useRef } from 'react';
import { useBotStore } from '@/stores/botStore';

/**
 * Module-level job registry so jobs persist across re-renders / component remounts.
 * Structure: Record<`${botId}::${jobId}`, { jobType, taskStatus, botId }>
 */
const jobRegistry = {};
const jobListeners = new Set();

function notifyAll() {
  jobListeners.forEach((fn) => fn({ ...jobRegistry }));
}

/**
 * Start polling a background job via /background/:jobId.
 * Safe to call multiple times – ignores duplicate jobIds for the same bot.
 */
export function startBackgroundJob(fetchBackgroundJob, botId, jobId, jobType = 'download_data') {
  const key = `${botId}::${jobId}`;
  if (jobRegistry[key]) return;
  jobRegistry[key] = { jobType, taskStatus: null, botId };
  notifyAll();

  const interval = setInterval(async () => {
    try {
      const status = await fetchBackgroundJob(botId, jobId);
      if (!status) { clearInterval(interval); return; }
      jobRegistry[key] = { ...jobRegistry[key], taskStatus: status };
      notifyAll();
      if (!status.running) clearInterval(interval);
    } catch (e) {
      console.error('background job poll failed:', e);
      clearInterval(interval);
    }
  }, 1000);
}

export function clearFinishedJobs() {
  Object.entries(jobRegistry).forEach(([key, job]) => {
    if (job.taskStatus && !job.taskStatus.running) delete jobRegistry[key];
  });
  notifyAll();
}

/**
 * React hook — returns live job list and helpers.
 */
export function useBackgroundJob() {
  const [jobs, setJobs] = useState({ ...jobRegistry });
  const { fetchBackgroundJob, selectedBotId } = useBotStore();

  useEffect(() => {
    const fn = (updated) => setJobs(updated);
    jobListeners.add(fn);
    return () => jobListeners.delete(fn);
  }, []);

  const startJob = useCallback(
    (jobId, jobType) => {
      if (!selectedBotId) return;
      startBackgroundJob(fetchBackgroundJob, selectedBotId, jobId, jobType);
    },
    [fetchBackgroundJob, selectedBotId]
  );

  return { jobs, startJob, clearFinishedJobs };
}
