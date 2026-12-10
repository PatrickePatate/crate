import { Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import '../../css/collection.css';
import '../../css/social.css';
import { Cover } from '../components/collection/ui';
import type { Release, SearchResult } from '../components/collection/types';
import Layout from '../components/Layout';

interface Wish {
    id: number;
    discogs_id: number;
    artist: string;
    title: string;
    year: number | null;
    cover_url: string | null;
    owners: { name: string; handle: string }[];
}

export default function Wishlist({ wishes }: { wishes: Wish[] }) {
    const [q, setQ] = useState('');
    const [results, setResults] = useState<SearchResult[]>([]);
    const [error, setError] = useState('');
    const [busy, setBusy] = useState(false);

    useEffect(() => {
        const term = q.trim();
        if (term.length < 2) {
            setResults([]);
            return;
        }
        const ctl = new AbortController();
        const timer = setTimeout(() => {
            fetch(`/discogs/search?q=${encodeURIComponent(term)}`, { signal: ctl.signal, headers: { Accept: 'application/json' } })
                .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
                .then((r: SearchResult[]) => {
                    setError('');
                    setResults(r.slice(0, 8));
                })
                .catch((e) => e?.name !== 'AbortError' && setError('Recherche Discogs indisponible.'));
        }, 350);
        return () => {
            clearTimeout(timer);
            ctl.abort();
        };
    }, [q]);

    async function add(id: number) {
        setBusy(true);
        try {
            const r = await fetch(`/discogs/releases/${id}`, { headers: { Accept: 'application/json' } });
            if (!r.ok) throw new Error();
            const rel: Release = await r.json();
            router.post('/wishlist', { discogs_id: rel.id, artist: rel.artist, title: rel.title, year: rel.year, cover_url: rel.cover_image }, {
                preserveScroll: true,
                onSuccess: () => {
                    setQ('');
                    setResults([]);
                },
                onFinish: () => setBusy(false),
            });
        } catch {
            setError('Impossible de récupérer ce disque.');
            setBusy(false);
        }
    }

    return (
        <Layout title="Envies" extra={`${wishes.length} ${wishes.length > 1 ? 'envies' : 'envie'}`}>
            <div className="panel cx">
                <h1>Envies</h1>
                <section className="soc-add">
                    <input type="search" value={q} onChange={(e) => setQ(e.target.value)} placeholder="Chercher un disque sur Discogs…" aria-label="Chercher un disque sur Discogs" autoComplete="off" />
                    {error && <p className="soc-err" role="alert">{error}</p>}
                    {results.length > 0 && (
                        <ul>
                            {results.map((r) => (
                                <li key={r.id}>
                                    {r.thumb && <img src={r.thumb} alt="" referrerPolicy="no-referrer" />}
                                    <span>
                                        {r.title}
                                        {r.year ? ` (${r.year})` : ''}
                                    </span>
                                    <button type="button" className="secondary sm" disabled={busy || wishes.some((w) => w.discogs_id === r.id)} onClick={() => add(r.id)}>
                                        Ajouter
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                {wishes.length === 0 ? (
                    <p className="soc-empty">Ta liste est vide. Cherche un disque ci-dessus, ou ajoute-en depuis la collection d’un pote.</p>
                ) : (
                    <ul className="soc-list">
                        {wishes.map((w) => (
                            <li key={w.id}>
                                <span className="thumb">
                                    <Cover src={w.cover_url} name={w.artist} remote={!!w.cover_url?.startsWith('http')} />
                                </span>
                                <div className="grow">
                                    <b>{w.title}</b>
                                    <span>
                                        {w.artist}
                                        {w.year ? ` · ${w.year}` : ''}
                                    </span>
                                    {w.owners.length > 0 && (
                                        <span>
                                            Chez :{' '}
                                            {w.owners.map((o, i) => (
                                                <span key={o.handle}>
                                                    {i > 0 && ', '}
                                                    <Link href={`/friends/${o.handle}`}>{o.name}</Link>
                                                </span>
                                            ))}
                                        </span>
                                    )}
                                </div>
                                <button type="button" className="secondary sm" aria-label={`Retirer ${w.title}`} onClick={() => router.delete(`/wishlist/${w.id}`, { preserveScroll: true })}>
                                    Retirer
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </Layout>
    );
}
