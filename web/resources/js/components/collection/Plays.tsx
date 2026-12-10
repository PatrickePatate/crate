import { useEffect, useState } from 'react';

type PlayInfo = { count: number; last_played_at: string | null };

function ago(iso: string) {
    const days = Math.floor((Date.now() - new Date(iso.replace(' ', 'T')).getTime()) / 86_400_000);
    if (days < 1) return "aujourd'hui";
    return days === 1 ? 'hier' : `il y a ${days} jours`;
}

export default function Plays({ vinylId }: { vinylId: number }) {
    const [info, setInfo] = useState<PlayInfo | null>(null);

    useEffect(() => {
        fetch(`/vinyls/${vinylId}/plays`, { headers: { Accept: 'application/json' } })
            .then((r) => (r.ok ? r.json() : null))
            .then(setInfo)
            .catch(() => setInfo(null));
    }, [vinylId]);

    if (!info) return null;
    if (!info.count || !info.last_played_at) return <p className="text-sm opacity-60">Jamais écouté</p>;

    return (
        <p className="text-sm opacity-60">
            Écouté {ago(info.last_played_at)} · {info.count} écoute{info.count > 1 ? 's' : ''}
        </p>
    );
}
