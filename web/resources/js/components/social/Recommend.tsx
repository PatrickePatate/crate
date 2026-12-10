import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import type { Vinyl } from '../collection/types';

interface Friend {
    handle: string;
    name: string;
    dnd: boolean;
}

/** Recommander un disque à un pote, avec une note facultative. */
export default function Recommend({ vinyl }: { vinyl: Vinyl }) {
    const [friends, setFriends] = useState<Friend[]>([]);
    const [open, setOpen] = useState(false);
    const [handle, setHandle] = useState('');
    const [note, setNote] = useState('');
    const [busy, setBusy] = useState(false);

    useEffect(() => {
        if (!open || friends.length) return;
        fetch('/friends.json', { headers: { Accept: 'application/json' } })
            .then((r) => (r.ok ? r.json() : []))
            .then((f: Friend[]) => setFriends(f.filter((x) => !x.dnd)))
            .catch(() => {});
    }, [open, friends.length]);

    function send(e: React.FormEvent) {
        e.preventDefault();
        setBusy(true);
        router.post(
            `/messages/${handle}`,
            { recommendation: { artist: vinyl.artist, title: vinyl.title, discogs_id: vinyl.discogs_id, cover_url: vinyl.cover_path ? `${window.location.origin}${vinyl.cover_path}` : undefined, note } },
            { preserveScroll: true, onSuccess: () => setOpen(false), onFinish: () => setBusy(false) },
        );
    }

    if (!open) {
        return (
            <button type="button" className="cx-heart" onClick={() => setOpen(true)}>
                Recommander à un pote
            </button>
        );
    }
    return (
        <form className="cx-form" onSubmit={send}>
            <label>
                Pote
                <select value={handle} onChange={(e) => setHandle(e.target.value)} required>
                    <option value="">Choisir…</option>
                    {friends.map((f) => (
                        <option key={f.handle} value={f.handle}>
                            {f.name}
                        </option>
                    ))}
                </select>
            </label>
            <label>
                Note (facultative)
                <input value={note} onChange={(e) => setNote(e.target.value)} maxLength={300} />
            </label>
            <button disabled={busy || !handle}>Envoyer</button>
        </form>
    );
}
