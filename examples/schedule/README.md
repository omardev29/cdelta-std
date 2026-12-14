# Running a calendar planner under a supervisor

[Calendar jobs](calendar_jobs.cdt) registers a cron expression in
Europe/Madrid and a UTC one-shot. [Recoverable job](recoverable_job.cdt)
waits for one due job and checkpoints its delivery. In a long-running
application, keep the same planner, call `schedule.next(jobs)?` inside
a loop, and dispatch on each returned job ID. Leave the loop on `None`.

For example, the service section for a compiled worker might look like this:

```ini
[Service]
Type=simple
WorkingDirectory=/var/lib/report-worker
ExecStart=/usr/local/bin/report-worker
Restart=on-failure
```

Set the paths for your installation. Keep one process per state file.
A checkpoint records the delivery of a job. Make the job's application
logic idempotent when its own completion status needs recoverability.
