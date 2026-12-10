import { router } from '@inertiajs/react';
import { useState } from 'react';

import { assign, toggleIn } from './Collections';
import { Cover, Facts, Icon, Sheet, Tracks, closeDialog } from './ui';
import { type CollectionGroup, type Vinyl, money } from './types';
import Owners from './Owners';
import Plays from './Plays';
import Recommend from '../social/Recommend';
import { PROVIDERS, albumUrl, searchUrl, useProviders } from './streaming';

const CONDITIONS = ['M', 'NM', 'VG+', 'VG', 'G+', 'G', 'F', 'P'];

export default function Detail({ vinyl: v, collections, onClose }: { vinyl: Vinyl; collections: CollectionGroup[]; onClose: () => void }) {
    const [editing, setEditing] = useState(false);
    const [confirming, setConfirming] = useState(false);
    const [busy, setBusy] = useState(false);
    const [form, setForm] = useState({ condition: v.condition ?? '', purchase_date: v.purchase_date ?? '', notes: v.notes ?? '', tags: v.tags.join(', ') });
    const fav = collections.find((c) => c.is_favorites);
    const done = (el: HTMLElement | null) => closeDialog(el);
    const [anchor, setAnchor] = useState<HTMLElement | null>(null);
    const [chosen] = useProviders();
    const only = chosen.length === 1 ? chosen[0] : null;
    // Aucun service choisi : on propose les deux.
    const listen = only ? [only] : chosen.length ? chosen : PROVIDERS.map((p) => p.id);

    function save(e: React.FormEvent) {
        e.preventDefault();
        setBusy(true);
        router.patch(`/vinyls/${v.id}`, form, {
            preserveScroll: true,
            onSuccess: () => done(anchor),
            onFinish: () => setBusy(false),
        });
    }

    function remove() {
        setBusy(true);
        router.delete(`/vinyls/${v.id}`, { preserveScroll: true, onSuccess: () => done(anchor), onFinish: () => setBusy(false) });
    }

    return (
        <Sheet onClose={onClose} className="cx-detail" label={`${v.artist}, ${v.title}`}>
            <div ref={setAnchor} className="cx-detail-in">
                {v.cover_path && <img className="cx-backdrop" src={v.cover_path} alt="" aria-hidden="true" />}
                <button type="button" className="cx-x" aria-label="Fermer" onClick={(e) => done(e.currentTarget)}>
                    <Icon.close />
                </button>
                <div className="cx-detail-cover">
                    <Cover src={v.cover_path} name={v.artist} />
                </div>
                <div className="cx-detail-body">
                    <p className="cx-artist">{v.artist}</p>
                    <h2 className="cx-title">{v.title}</h2>
                    <Owners vinylId={v.id} />
                    <Plays vinylId={v.id} />
                    <Recommend vinyl={v} />
                    {fav && (
                        <button type="button" className="cx-heart" aria-pressed={v.collection_ids.includes(fav.id)} onClick={() => assign(v, toggleIn(v, collections, fav.id))}>
                            {v.collection_ids.includes(fav.id) ? '♥ Dans mes favoris' : '♡ Ajouter aux favoris'}
                        </button>
                    )}
                    {v.genres.length > 0 && (
                        <p className="cx-tags">
                            {v.genres.map((g) => (
                                <span key={g}>{g}</span>
                            ))}
                        </p>
                    )}

                    {editing ? (
                        <form onSubmit={save} className="cx-form">
                            <label>
                                État du vinyle
                                <div className="cx-conds" role="radiogroup" aria-label="État">
                                    {['', ...CONDITIONS].map((c) => (
                                        <button
                                            key={c || 'none'}
                                            type="button"
                                            role="radio"
                                            aria-checked={form.condition === c}
                                            className={form.condition === c ? 'on' : ''}
                                            onClick={() => setForm({ ...form, condition: c })}
                                        >
                                            {c || '—'}
                                        </button>
                                    ))}
                                </div>
                            </label>
                            <label>
                                Acheté le
                                <input type="date" value={form.purchase_date} onChange={(e) => setForm({ ...form, purchase_date: e.target.value })} />
                            </label>
                            <label>
                                Tags (séparés par des virgules)
                                <input value={form.tags} maxLength={400} onChange={(e) => setForm({ ...form, tags: e.target.value })} placeholder="soirée, rare, à écouter" />
                            </label>
                            <label>
                                Notes
                                <textarea rows={3} value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} />
                            </label>
                            <div className="cx-actions">
                                <button className="cx-btn primary" disabled={busy}>
                                    Enregistrer
                                </button>
                                <button type="button" className="cx-btn" onClick={() => setEditing(false)}>
                                    Annuler
                                </button>
                            </div>
                        </form>
                    ) : (
                        <>
                            <Facts
                                rows={[
                                    ['Label', v.label],
                                    ['Année', v.year],
                                    ['État', v.condition],
                                    ['Acheté le', v.purchase_date],
                                    ['Notes', v.notes],
                                    ['Pays', v.country],
                                    ['Tags', v.tags.map((t) => `#${t}`).join(' ')],
                                    ['Prix estimé', v.price_low === null ? null : `${money(v.price_low, v.price_currency)}${v.price_median !== null && v.price_median !== v.price_low ? ` à ${money(v.price_median, v.price_currency)}` : ''}`],
                                ]}
                            />
                            <section aria-label="Collections">
                                <h3 className="cx-sub">Collections</h3>
                                <div className="cx-chips wrap" role="group" aria-label="Collections du disque">
                                    {collections.filter((c) => !c.is_favorites).map((c) => (
                                        <button key={c.id} type="button" aria-pressed={v.collection_ids.includes(c.id)} onClick={() => assign(v, toggleIn(v, collections, c.id))}>
                                            {c.kind === 'physical' ? '▥ ' : ''}{c.name}
                                        </button>
                                    ))}
                                    {collections.length < 2 && <small>Crée une collection depuis la liste.</small>}
                                </div>
                            </section>
                            <div className="cx-actions">
                                <button type="button" className="cx-btn primary" onClick={() => setEditing(true)}>
                                    Modifier
                                </button>
                                <a className="cx-btn" href={`https://www.discogs.com/release/${v.discogs_id}`} target="_blank" rel="noopener noreferrer">
                                    Ouvrir dans Discogs
                                </a>
                                {listen.map((p) => (
                                    <a key={p} className={`cx-btn${only ? ' primary' : ''}`} href={albumUrl(p, v.artist, v.title, v.spotify_album_id)} target="_blank" rel="noopener noreferrer">
                                        Écouter sur {PROVIDERS.find((x) => x.id === p)!.name}
                                    </a>
                                ))}
                            </div>
                        </>
                    )}

                    <Tracks tracks={v.tracklist} search={only ? (t) => searchUrl(only, `${v.artist} ${t}`) : undefined} />

                    <section className="cx-danger" aria-label="Zone sensible">
                        {confirming ? (
                            <>
                                <p>Retirer « {v.title} » de ta collection ? Cette action est définitive.</p>
                                <div className="cx-actions">
                                    <button type="button" className="cx-btn danger" disabled={busy} onClick={remove} autoFocus>
                                        Oui, retirer
                                    </button>
                                    <button type="button" className="cx-btn" onClick={() => setConfirming(false)}>
                                        Garder
                                    </button>
                                </div>
                            </>
                        ) : (
                            <button type="button" className="cx-btn danger-ghost" onClick={() => setConfirming(true)}>
                                Retirer de ma collection
                            </button>
                        )}
                    </section>
                </div>
            </div>
        </Sheet>
    );
}
