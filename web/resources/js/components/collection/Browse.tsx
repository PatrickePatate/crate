import { router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import '../../../css/collection.css';
import '../../../css/social.css';
import { IconHeart } from '../ui';
import { Cover, Facts, Icon, Sheet, Tracks, closeDialog } from './ui';
import type { Vinyl } from './types';

export interface Wished {
    id: number;
    discogs_id: number;
}

interface Props {
    vinyls: Vinyl[];
    /** Set when the viewer is signed in: enables the wishlist actions. */
    wishes?: Wished[];
    owned?: number[];
    signedIn?: boolean;
    /** Friend's collections (non-empty) and vinyl id -> collection ids: enables the collection filter. */
    collections?: { id: number; name: string; count: number }[];
    memberships?: Record<string, number[]>;
}

/** Read-only collection of someone else: search, grid, detail sheet, wishlist action. */
export default function Browse({ vinyls, wishes = [], owned = [], signedIn = false, collections = [], memberships = {} }: Props) {
    const [query, setQuery] = useState('');
    const [coll, setColl] = useState<number | null>(null);
    const [openId, setOpenId] = useState<number | null>(null);
    const [busy, setBusy] = useState(false);

    const shown = useMemo(() => {
        const words = query.toLowerCase().split(/\s+/).filter(Boolean);
        return vinyls
            .filter((v) => coll === null || memberships[v.id]?.includes(coll))
            .filter((v) => {
                const hay = [v.artist, v.title, v.label, v.year, ...v.genres].join(' ').toLowerCase();
                return words.every((w) => hay.includes(w));
            })
            .sort((a, b) => a.artist.localeCompare(b.artist, 'fr') || a.title.localeCompare(b.title, 'fr'));
    }, [vinyls, query, coll, memberships]);

    const wishOf = (v: Vinyl) => wishes.find((w) => w.discogs_id === v.discogs_id);
    const has = (v: Vinyl) => owned.includes(v.discogs_id);

    function toggle(v: Vinyl) {
        const wish = wishOf(v);
        setBusy(true);
        const opts = { preserveScroll: true, onFinish: () => setBusy(false) };
        if (wish) router.delete(`/wishlist/${wish.id}`, opts);
        else router.post('/wishlist', { discogs_id: v.discogs_id, artist: v.artist, title: v.title, year: v.year, cover_url: v.cover_path }, opts);
    }

    const open = vinyls.find((v) => v.id === openId) ?? null;

    return (
        <div className="cx cx-page">
            <section className="cx-hero" aria-label="Collection">
                <h2 className="cx-count">
                    {vinyls.length} <span>{vinyls.length > 1 ? 'disques' : 'disque'}</span>
                </h2>
                {vinyls.length > 0 && (
                    <div className="cx-search">
                        <Icon.search />
                        <input
                            type="text"
                            role="searchbox"
                            value={query}
                            onChange={(e) => setQuery(e.target.value)}
                            placeholder="Artiste, titre, genre…"
                            aria-label="Rechercher dans la collection"
                            autoComplete="off"
                        />
                    </div>
                )}
                {collections.length > 0 && (
                    <div className="cx-chips" role="group" aria-label="Filtrer par collection">
                        {collections.map((c) => (
                            <button key={c.id} type="button" aria-pressed={coll === c.id} onClick={() => setColl(coll === c.id ? null : c.id)}>
                                {c.name} <small>{c.count}</small>
                            </button>
                        ))}
                    </div>
                )}
            </section>

            {vinyls.length === 0 ? (
                <div className="cx-empty">
                    <div className="cx-disc big" aria-hidden="true" />
                    <h3>Caisse vide</h3>
                </div>
            ) : shown.length === 0 ? (
                <div className="cx-empty">
                    <h3>Aucun disque ne correspond</h3>
                </div>
            ) : (
                <ul className="cx-grid">
                    {shown.map((v) => (
                        <li key={v.id} className="soc-li">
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
                            </button>
                            {signedIn && !has(v) && (
                                <button
                                    type="button"
                                    className="soc-wish"
                                    aria-pressed={!!wishOf(v)}
                                    aria-label={wishOf(v) ? 'Dans tes envies, retirer' : 'Ajouter à mes envies'}
                                    title={wishOf(v) ? 'Dans tes envies' : 'Ajouter à mes envies'}
                                    disabled={busy}
                                    onClick={() => toggle(v)}
                                >
                                    <IconHeart />
                                </button>
                            )}
                        </li>
                    ))}
                </ul>
            )}

            {open && (
                <Sheet onClose={() => setOpenId(null)} className="cx-detail" label={`${open.artist}, ${open.title}`}>
                    <div className="cx-detail-in">
                        {open.cover_path && <img className="cx-backdrop" src={open.cover_path} alt="" aria-hidden="true" />}
                        <button type="button" className="cx-x" aria-label="Fermer" onClick={(e) => closeDialog(e.currentTarget)}>
                            <Icon.close />
                        </button>
                        <div className="cx-detail-cover">
                            <Cover src={open.cover_path} name={open.artist} />
                        </div>
                        <div className="cx-detail-body">
                            <p className="cx-artist">{open.artist}</p>
                            <h2 className="cx-title">{open.title}</h2>
                            {open.genres.length > 0 && (
                                <p className="cx-tags">
                                    {open.genres.map((g) => (
                                        <span key={g}>{g}</span>
                                    ))}
                                </p>
                            )}
                            <Facts rows={[['Label', open.label], ['Année', open.year]]} />
                            <div className="cx-actions">
                                <a className="cx-btn" href={`https://www.discogs.com/release/${open.discogs_id}`} target="_blank" rel="noopener noreferrer">
                                    Ouvrir dans Discogs
                                </a>
                            </div>
                            {signedIn &&
                                (has(open) ? (
                                    <p className="soc-note">Tu l’as déjà</p>
                                ) : (
                                    <div className="cx-actions">
                                        <button type="button" className={wishOf(open) ? 'cx-btn' : 'cx-btn primary'} disabled={busy} onClick={() => toggle(open)}>
                                            {wishOf(open) ? 'Dans tes envies · retirer' : 'Ajouter à mes envies'}
                                        </button>
                                    </div>
                                ))}
                            <Tracks tracks={open.tracklist} />
                        </div>
                    </div>
                </Sheet>
            )}
        </div>
    );
}
