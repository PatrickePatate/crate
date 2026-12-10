import { useEffect, useRef, useState } from 'react';

export interface Job {
    status: 'running' | 'done' | 'failed';
    total: number;
    done: number;
    failed: number;
    error: string | null;
    source: string | null;
}

/** Polls the latest background job of a kind every 2 s while it runs; `reload` bumps to re-check after starting one. */
export function useJob(kind: 'collection' | 'prices', reload: number, onFinish?: () => void) {
    const [job, setJob] = useState<Job | null>(null);
    const was = useRef<string | null>(null);
    useEffect(() => {
        let stop = false;
        let timer: ReturnType<typeof setTimeout>;
        const poll = async () => {
            const res = await fetch(`/imports/${kind}`, { headers: { Accept: 'application/json' } }).catch(() => null);
            if (stop) return;
            const next: Job | null = res?.ok ? await res.json() : null;
            setJob(next);
            if (was.current === 'running' && next && next.status !== 'running') onFinish?.();
            was.current = next?.status ?? null;
            if (!next || next.status === 'running') timer = setTimeout(poll, 2000);
        };
        void poll();
        return () => {
            stop = true;
            clearTimeout(timer);
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [kind, reload]);
    return job;
}

export function JobBar({ job, noun }: { job: Job | null; noun: string }) {
    if (!job) return null;
    const pct = job.total ? Math.round(((job.done + job.failed) / job.total) * 100) : job.status === 'done' ? 100 : 0;
    const label =
        job.status === 'running'
            ? job.total
                ? `${job.done + job.failed} sur ${job.total} ${noun}…`
                : 'Préparation…'
            : job.status === 'done'
              ? `Terminé : ${job.done} ${noun}${job.failed ? `, ${job.failed} en échec` : ''}.`
              : `Échec : ${job.error ?? 'erreur inconnue'}`;
    return (
        <div role="status" aria-live="polite">
            <div className="lib-progress" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct}>
                <i style={{ width: `${pct}%` }} />
            </div>
            <p className="note">{label}</p>
        </div>
    );
}
