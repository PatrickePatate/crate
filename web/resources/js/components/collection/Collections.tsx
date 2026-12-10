import { router } from '@inertiajs/react';
import { useState } from 'react';

import type { CollectionGroup, Vinyl } from './types';

/** Replaces the collections a record belongs to; a second physical one swaps the first. */
export function assign(v: Vinyl, ids: number[]) {
    router.put(`/vinyls/${v.id}/collections`, { collection_ids: ids }, { preserveScroll: true, preserveState: true });
}

export function toggleIn(v: Vinyl, groups: CollectionGroup[], id: number) {
    const target = groups.find((g) => g.id === id);
    if (!target) return v.collection_ids;
    if (v.collection_ids.includes(id)) return v.collection_ids.filter((x) => x !== id);
    const dropped = target.kind === 'physical' ? groups.filter((g) => g.kind === 'physical').map((g) => g.id) : [];
    return [...v.collection_ids.filter((x) => !dropped.includes(x)), id];
}

/** Filter bar: Toutes · Favoris ★ · each collection, plus create/rename/delete for the selected one. */
export default function Collections({ groups, active, total, onSelect }: { groups: CollectionGroup[]; active: number | null; total: number; onSelect: (id: number | null) => void }) {
    const [mode, setMode] = useState<'new' | 'rename' | 'delete' | null>(null);
    const [name, setName] = useState('');
    const [kind, setKind] = useState<'list' | 'physical'>('list');
    const current = groups.find((g) => g.id === active) ?? null;
    const close = () => {
        setMode(null);
        setName('');
    };

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (!name.trim()) return;
        const opts = { preserveScroll: true, preserveState: true, onSuccess: close };
        if (mode === 'new') router.post('/collections', { name, kind }, opts);
        else if (current) router.patch(`/collections/${current.id}`, { name }, opts);
    }

    return (
        <div className="cx-colls">
            <div className="cx-chips" role="group" aria-label="Collections">
                <button type="button" aria-pressed={active === null} onClick={() => onSelect(null)}>
                    Toutes <small>{total}</small>
                </button>
                {groups.map((g) => (
                    <button key={g.id} type="button" aria-pressed={active === g.id} onClick={() => onSelect(active === g.id ? null : g.id)}>
                        {g.is_favorites ? '★ ' : g.kind === 'physical' ? '▥ ' : ''}
                        {g.name} <small>{g.count}</small>
                    </button>
                ))}
                <button type="button" className="cx-add" onClick={() => setMode(mode === 'new' ? null : 'new')} aria-expanded={mode === 'new'}>
                    + Collection
                </button>
            </div>

            {current && !current.is_favorites && mode === null && (
                <p className="cx-coll-tools">
                    <button type="button" className="cx-link" onClick={() => { setName(current.name); setMode('rename'); }}>Renommer « {current.name} »</button>
                    <button type="button" className="cx-link" onClick={() => setMode('delete')}>Supprimer</button>
                </p>
            )}

            {(mode === 'new' || mode === 'rename') && (
                <form className="cx-coll-form" onSubmit={submit}>
                    <input value={name} onChange={(e) => setName(e.target.value)} maxLength={40} placeholder="Nom (Bac 3, Salon, Soirée…)" aria-label="Nom de la collection" autoFocus />
                    {mode === 'new' && (
                        <select value={kind} onChange={(e) => setKind(e.target.value as 'list' | 'physical')} aria-label="Type">
                            <option value="list">Liste</option>
                            <option value="physical">Rangement physique</option>
                        </select>
                    )}
                    <button className="cx-btn primary">{mode === 'new' ? 'Créer' : 'Renommer'}</button>
                    <button type="button" className="cx-btn" onClick={close}>Annuler</button>
                </form>
            )}

            {mode === 'delete' && current && (
                <div className="cx-coll-form">
                    <span>Supprimer « {current.name} » ? Les disques restent dans ta collection.</span>
                    <button type="button" className="cx-btn danger" onClick={() => router.delete(`/collections/${current.id}`, { preserveScroll: true, preserveState: true, onSuccess: () => { onSelect(null); close(); } })}>
                        Supprimer
                    </button>
                    <button type="button" className="cx-btn" onClick={close}>Garder</button>
                </div>
            )}
        </div>
    );
}
