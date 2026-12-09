import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Cover, Facts, Icon, Sheet, Tracks, closeDialog } from './ui';
import type { Vinyl } from './types';

const CONDITIONS = ['M', 'NM', 'VG+', 'VG', 'G+', 'G', 'F', 'P'];

export default function Detail({ vinyl: v, onClose }: { vinyl: Vinyl; onClose: () => void }) {
    const [editing, setEditing] = useState(false);
    const [confirming, setConfirming] = useState(false);
    const [busy, setBusy] = useState(false);
    const [form, setForm] = useState({ condition: v.condition ?? '', purchase_date: v.purchase_date ?? '', notes: v.notes ?? '' });
    const done = (el: HTMLElement | null) => closeDialog(el);
    const [anchor, setAnchor] = useState<HTMLElement | null>(null);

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
                                ]}
                            />
                            <div className="cx-actions">
                                <button type="button" className="cx-btn primary" onClick={() => setEditing(true)}>
                                    Modifier
                                </button>
                            </div>
                        </>
                    )}

                    <Tracks tracks={v.tracklist} />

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
