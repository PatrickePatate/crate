import { Link } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';

import '../../css/collection.css';
import Collections, { assign, toggleIn } from '../components/collection/Collections';
import Detail from '../components/collection/Detail';
import Scanner from '../components/collection/Scanner';
import type { CollectionGroup, Vinyl } from '../components/collection/types';
import { Cover, Icon } from '../components/collection/ui';
import Layout from '../components/Layout';

type Sort = 'added_at' | 'artist' | 'year';
type View = 'grid' | 'list';

const SORTS: [Sort, string][] = [
    ['added_at', 'Récents'],
    ['artist', 'Artiste'],
    ['year', 'Année'],
];

const sorters: Record<Sort, (a: Vinyl, b: Vinyl) => number> = {
    added_at: (a, b) => b.added_at.localeCompare(a.added_at) || b.id - a.id,
    artist: (a, b) => a.artist.localeCompare(b.artist, 'fr') || a.title.localeCompare(b.title, 'fr'),
    year: (a, b) => (a.year ?? 9999) - (b.year ?? 9999) || a.artist.localeCompare(b.artist, 'fr'),
};

const plural = (n: number, one: string, many = `${one}s`) => `${n} ${n > 1 ? many : one}`;

export default function Collection({ vinyls, collections, discogs }: { vinyls: Vinyl[]; collections: CollectionGroup[]; discogs: boolean }) {
    const [query, setQuery] = useState('');
    const [sort, setSort] = useState<Sort>('added_at');
    const [genre, setGenre] = useState<string | null>(null);
    const [coll, setColl] = useState<number | null>(null);
    const [tag, setTag] = useState<string | null>(null);
    const [openId, setOpenId] = useState<number | null>(null);
    const [scanning, setScanning] = useState(false);
    const [view, setView] = useState<View>(() => (localStorage.getItem('crate-view') === 'list' ? 'list' : 'grid'));
    const search = useRef<HTMLInputElement>(null);
    useEffect(() => localStorage.setItem('crate-view', view), [view]);

    // "/" focuses the search unless the user is already typing or a dialog is open.
    useEffect(() => {
        const onKey = (e: KeyboardEvent) => {
            const t = e.target as HTMLElement;
            if (e.key !== '/' || e.metaKey || e.ctrlKey || e.altKey || t.closest('input,textarea,select,dialog,[contenteditable]')) return;
            e.preventDefault();
            search.current?.focus();
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, []);

    const stats = useMemo(() => {
        const counts = new Map<string, number>();
        vinyls.forEach((v) => v.genres.forEach((g) => counts.set(g, (counts.get(g) ?? 0) + 1)));
        const tagCounts = new Map<string, number>();
        vinyls.forEach((v) => v.tags.forEach((t) => tagCounts.set(t, (tagCounts.get(t) ?? 0) + 1)));
        const tags = [...tagCounts].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0], 'fr'));
        const genres = [...counts].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0], 'fr'));
        return {
            genres,
            tags,
            artists: new Set(vinyls.map((v) => v.artist.toLowerCase())).size,
            decades: new Set(vinyls.filter((v) => v.year).map((v) => Math.floor(v.year! / 10) * 10)).size,
        };
    }, [vinyls]);

    const shown = useMemo(() => {
        const words = query.toLowerCase().split(/\s+/).filter(Boolean);
        return vinyls
            .filter((v) => {
                if (genre && !v.genres.includes(genre)) return false;
                if (tag && !v.tags.includes(tag)) return false;
                if (coll !== null && !v.collection_ids.includes(coll)) return false;
                const hay = [v.artist, v.title, v.label, v.year, ...v.genres, ...v.tags, ...v.collection_ids.map((id) => collections.find((c) => c.id === id)?.name)].join(' ').toLowerCase();
                return words.every((w) => hay.includes(w));
            })
            .sort(sorters[sort]);
    }, [vinyls, query, sort, genre, tag, coll, collections]);

    const open = vinyls.find((v) => v.id === openId) ?? null;
    const filtered = query.trim() !== '' || genre !== null || tag !== null || coll !== null;
    const fav = collections.find((c) => c.is_favorites);
    const reset = () => {
        setQuery('');
        setGenre(null);
        setTag(null);
        setColl(null);
        search.current?.focus();
    };
    const scanBtn = discogs && (
        <button type="button" className="cx-btn primary cx-scan-cta" onClick={() => setScanning(true)}>
            <Icon.scan /> Scanner un disque
        </button>
    );

    return (
        <Layout title="Ma collection" extra={plural(vinyls.length, 'disque')}>
            <div className="cx cx-page">
                <section className="cx-hero" aria-label="Ma collection">
                    <div className="cx-hero-top">
                        <div>
                            <h2 className="cx-count">
                                {vinyls.length} <span>{vinyls.length > 1 ? 'disques' : 'disque'}</span>
                            </h2>
                            {vinyls.length > 0 && (
                                <ul className="cx-stats">
                                    <li>{plural(stats.artists, 'artiste')}</li>
                                    {stats.genres[0] && <li>Surtout {stats.genres[0][0]}</li>}
                                    {stats.decades > 0 && <li>{plural(stats.decades, 'décennie')}</li>}
                                </ul>
                            )}
                        </div>
                        {scanBtn}
                    </div>

                    {vinyls.length > 0 && (
                        <>
                            <div className="cx-search">
                                <Icon.search />
                                <input
                                    ref={search}
                                    type="text"
                                    role="searchbox"
                                    value={query}
                                    onChange={(e) => setQuery(e.target.value)}
                                    onKeyDown={(e) => e.key === 'Escape' && query && setQuery('')}
                                    placeholder="Artiste, titre, genre, tag…"
                                    aria-label="Rechercher dans la collection"
                                    aria-keyshortcuts="/"
                                    autoComplete="off"
                                />
                                {query ? (
                                    <button type="button" className="cx-clear" aria-label="Effacer la recherche" onClick={() => { setQuery(''); search.current?.focus(); }}>
                                        <Icon.close />
                                    </button>
                                ) : (
                                    <kbd aria-hidden="true">/</kbd>
                                )}
                            </div>

                            <div className="cx-controls">
                                <div className="cx-seg" role="group" aria-label="Trier par">
                                    {SORTS.map(([k, label]) => (
                                        <button key={k} type="button" aria-pressed={sort === k} onClick={() => setSort(k)}>
                                            {label}
                                        </button>
                                    ))}
                                </div>
                                <div className="cx-seg icons" role="group" aria-label="Affichage">
                                    <button type="button" aria-pressed={view === 'grid'} aria-label="Grille" onClick={() => setView('grid')}>
                                        <Icon.grid />
                                    </button>
                                    <button type="button" aria-pressed={view === 'list'} aria-label="Liste" onClick={() => setView('list')}>
                                        <Icon.list />
                                    </button>
                                </div>
                            </div>

                            <Collections groups={collections} active={coll} total={vinyls.length} onSelect={setColl} />

                            {stats.tags.length > 0 && (
                                <div className="cx-chips" role="group" aria-label="Filtrer par tag">
                                    {stats.tags.map(([t, n]) => (
                                        <button key={t} type="button" aria-pressed={tag === t} onClick={() => setTag(tag === t ? null : t)}>
                                            #{t} <small>{n}</small>
                                        </button>
                                    ))}
                                </div>
                            )}

                            {stats.genres.length > 1 && (
                                <div className="cx-chips" role="group" aria-label="Filtrer par genre">
                                    {stats.genres.map(([g, n]) => (
                                        <button key={g} type="button" aria-pressed={genre === g} onClick={() => setGenre(genre === g ? null : g)}>
                                            {g} <small>{n}</small>
                                        </button>
                                    ))}
                                </div>
                            )}
                        </>
                    )}
                </section>

                {vinyls.length === 0 ? (
                    <div className="cx-empty">
                        <div className="cx-disc big" aria-hidden="true" />
                        <h3>Ta caisse est vide</h3>
                        <p>{discogs ? 'Scanne le code-barres d’un disque pour commencer ta collection.' : 'Ajoute tes disques depuis l’application de bureau, qui scanne les codes-barres.'}</p>
                        {discogs ? scanBtn : (
                            <Link href="/install" className="cx-btn primary">
                                <Icon.download /> Installer l’application
                            </Link>
                        )}
                    </div>
                ) : shown.length === 0 ? (
                    <div className="cx-empty">
                        <div className="cx-disc big" aria-hidden="true" />
                        <h3>Aucun disque ne correspond</h3>
                        <p>Rien pour {query.trim() ? `« ${query.trim()} »` : ''}{query.trim() && genre ? ' en ' : ''}{genre ?? ''}{tag ? ` #${tag}` : ''}.</p>
                        <button type="button" className="cx-btn primary" onClick={reset}>
                            Réinitialiser les filtres
                        </button>
                    </div>
                ) : (
                    <>
                        {filtered && (
                            <p className="cx-result-count" role="status">
                                {plural(shown.length, 'résultat')} sur {vinyls.length}
                                <button type="button" className="cx-link" onClick={reset}>Tout afficher</button>
                            </p>
                        )}
                        <ul className={`cx-${view}`}>
                            {shown.map((v) => (
                                <li key={v.id} className="cx-li">
                                    <button type="button" className="cx-item" onClick={() => setOpenId(v.id)} aria-label={`${v.artist}, ${v.title}${v.year ? `, ${v.year}` : ''}`}>
                                        <span className="cx-sleeve">
                                            <span className="cx-disc" aria-hidden="true" />
                                            <Cover src={v.cover_path} name={v.artist} />
                                        </span>
                                        <span className="cx-meta">
                                            <b>{v.title}</b>
                                            <span>{v.artist}</span>
                                        </span>
                                        <span className="cx-year">{v.year ?? ''}</span>
                                        {v.genres[0] && <span className="cx-genre">{v.genres[0]}</span>}
                                    </button>
                                    {fav && (
                                        <button
                                            type="button"
                                            className="cx-star"
                                            aria-pressed={v.collection_ids.includes(fav.id)}
                                            aria-label={v.collection_ids.includes(fav.id) ? 'Retirer des favoris' : 'Ajouter aux favoris'}
                                            onClick={() => assign(v, toggleIn(v, collections, fav.id))}
                                        >
                                            ★
                                        </button>
                                    )}
                                </li>
                            ))}
                        </ul>
                    </>
                )}

                {discogs && (
                    <button type="button" className="cx-fab" onClick={() => setScanning(true)}>
                        <Icon.scan /> Scanner
                    </button>
                )}
                {open && <Detail key={open.id} vinyl={open} collections={collections} onClose={() => setOpenId(null)} />}
                {scanning && <Scanner owned={vinyls} onClose={() => setScanning(false)} />}
            </div>
        </Layout>
    );
}
