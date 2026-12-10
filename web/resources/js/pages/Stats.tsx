import { router } from '@inertiajs/react';
import { useState } from 'react';

import '../../css/library.css';
import { JobBar, useJob } from '../components/collection/Progress';
import { money } from '../components/collection/types';
import Layout from '../components/Layout';

interface Bucket {
    label: string;
    count: number;
}

interface Props {
    stats: { total: number; decades: Bucket[]; genres: Bucket[]; labels: Bucket[]; countries: Bucket[]; months: Bucket[]; priced: number; value_low: number; value_median: number; currency: string | null };
    discogs: boolean;
}

function Bars({ title, rows, suffix = '' }: { title: string; rows: Bucket[]; suffix?: string }) {
    const max = Math.max(1, ...rows.map((r) => r.count));
    return (
        <section aria-label={title}>
            <h2>{title}</h2>
            {rows.length === 0 ? (
                <p className="note">Pas encore de données.</p>
            ) : (
                <ul className="lib-bars">
                    {rows.map((r) => (
                        <li key={r.label}>
                            <span title={r.label}>{r.label}{suffix}</span>
                            <span className="lib-bar" style={{ width: `${(r.count / max) * 100}%` }} role="img" aria-label={`${r.count}`} />
                            <b>{r.count}</b>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

export default function Stats({ stats, discogs }: Props) {
    const [round, setRound] = useState(0);
    const job = useJob('prices', round, () => router.reload());
    const running = job?.status === 'running';

    return (
        <Layout title="Statistiques">
            <div className="panel">
                <h1>Statistiques</h1>
                <ul className="lib-kpis">
                    <li><b>{stats.total}</b><small>disques</small></li>
                    <li>
                        <b>{stats.priced ? money(stats.value_median, stats.currency) : '—'}</b>
                        <small>{stats.priced ? `valeur estimée (bas ${money(stats.value_low, stats.currency)}, ${stats.priced} disques chiffrés)` : 'valeur estimée'}</small>
                    </li>
                </ul>
                {discogs && (
                    <p>
                        <button disabled={running} onClick={() => router.post('/prices/refresh', {}, { preserveScroll: true, onSuccess: () => setRound((r) => r + 1) })}>
                            {running ? 'Mise à jour…' : 'Mettre à jour les prix'}
                        </button>
                    </p>
                )}
                <JobBar job={job} noun="disques" />
                <div className="lib-grid">
                    <Bars title="Par décennie" rows={stats.decades} suffix="s" />
                    <Bars title="Par genre" rows={stats.genres} />
                    <Bars title="Par label" rows={stats.labels} />
                    <Bars title="Par pays" rows={stats.countries} />
                    <Bars title="Ajoutés par mois" rows={stats.months} />
                </div>
            </div>
        </Layout>
    );
}
