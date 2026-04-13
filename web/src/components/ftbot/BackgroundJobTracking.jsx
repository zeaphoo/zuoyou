import { Button } from '@/components/ui/button';
import { Progress } from '@/components/ui/progress';
import { Download, CheckCircle2, XCircle, Trash2, Loader2 } from 'lucide-react';
import { useBackgroundJob, clearFinishedJobs } from '@/hooks/useBackgroundJob';
import { cn } from '@/lib/utils';

function JobIcon({ category }) {
  if (category === 'download_data') return <Download className="h-4 w-4 shrink-0" />;
  return <Loader2 className="h-4 w-4 shrink-0 animate-spin" />;
}

function StatusIcon({ status }) {
  if (status === 'success') return <CheckCircle2 className="h-4 w-4 text-green-500 shrink-0" />;
  if (status === 'error') return <XCircle className="h-4 w-4 text-destructive shrink-0" />;
  if (status === 'running') return <Loader2 className="h-4 w-4 animate-spin text-primary shrink-0" />;
  return null;
}

export function BackgroundJobTracking() {
  const { jobs } = useBackgroundJob();
  const jobList = Object.entries(jobs);

  if (jobList.length === 0) return null;

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium">Background Jobs</span>
        <Button size="sm" variant="ghost" className="h-6 text-xs" onClick={clearFinishedJobs}>
          <Trash2 className="h-3 w-3 mr-1" />
          Clear done
        </Button>
      </div>

      <ul className="space-y-2">
        {jobList.map(([key, job]) => {
          const ts = job.taskStatus;
          const pct = ts?.progress != null ? Math.round(ts.progress) : null;
          const isDone = ts && !ts.running;

          return (
            <li
              key={key}
              className="border rounded-md p-2 space-y-1.5 bg-muted/30"
              title={key}
            >
              <div className="flex items-center gap-2">
                <JobIcon category={ts?.job_category ?? job.jobType} />
                <span className="text-xs flex-1 truncate">
                  {ts?.job_category ?? job.jobType}
                </span>
                <StatusIcon status={ts?.status} />
                {pct != null && (
                  <span className="text-xs text-muted-foreground tabular-nums">{pct}%</span>
                )}
              </div>

              {ts?.status && (
                <p className={cn('text-xs', isDone && ts.status === 'success' ? 'text-green-500' : isDone ? 'text-destructive' : 'text-muted-foreground')}>
                  {ts.status}
                </p>
              )}

              {pct != null && !isDone && (
                <Progress value={pct} className="h-1.5" />
              )}

              {/* Sub-task progress */}
              {ts?.progress_tasks && Object.entries(ts.progress_tasks).map(([tkey, t]) => (
                <div key={tkey} className="space-y-0.5">
                  <p className="text-xs text-muted-foreground">{t.description}</p>
                  <Progress
                    value={t.total ? Math.round((t.progress / t.total) * 100) : 0}
                    className={cn('h-1.5', isDone && ts.status === 'success' ? '[&>div]:bg-green-500' : '[&>div]:bg-amber-500')}
                  />
                </div>
              ))}
            </li>
          );
        })}
      </ul>
    </div>
  );
}
