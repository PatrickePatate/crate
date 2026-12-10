import { router } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

export interface Recommendation {
    artist: string;
    title: string;
    album?: string;
    cover_url?: string;
    spotify_url?: string;
    note?: string;
}

interface Message {
    id: number;
    from_me: boolean;
    body: string | null;
    recommendation: Recommendation | null;
    created_at: string;
}

/** Fil de discussion avec un pote ; sondage toutes les 10 s. */
export default function Chat({ handle, name, dnd }: { handle: string; name: string; dnd: boolean }) {
    const [messages, setMessages] = useState<Message[]>([]);
    const [text, setText] = useState('');
    const [error, setError] = useState<string | null>(null);
    const last = useRef(0);

    const load = useCallback(() => {
        fetch(`/messages/${handle}?after=${last.current}`, { headers: { Accept: 'application/json' } })
            .then((r) => (r.ok ? r.json() : []))
            .then((fresh: Message[]) => {
                if (!fresh.length) return;
                last.current = fresh[fresh.length - 1].id;
                setMessages((all) => [...all, ...fresh.filter((m) => !all.some((a) => a.id === m.id))]);
            })
            .catch(() => {});
    }, [handle]);

    useEffect(() => {
        load();
        const timer = setInterval(load, 10000);
        return () => clearInterval(timer);
    }, [load]);

    function send(e: React.FormEvent) {
        e.preventDefault();
        if (!text.trim()) return;
        setError(null);
        router.post(`/messages/${handle}`, { body: text }, {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                setText('');
                load();
            },
            onError: () => setError(`${name} ne souhaite pas être dérangé`),
        });
    }

    return (
        <section className="cx cx-page chat" aria-label={`Discussion avec ${name}`}>
            <h2>Discussion</h2>
            <ul className="chat-list">
                {messages.map((m) => (
                    <li key={m.id} className={m.from_me ? 'me' : 'them'}>
                        {m.recommendation && (
                            <div className="chat-reco">
                                {m.recommendation.cover_url && <img src={m.recommendation.cover_url} alt="" />}
                                <span>
                                    <small>À écouter</small>
                                    <b>{m.recommendation.title}</b>
                                    <span>{m.recommendation.artist}</span>
                                    {m.recommendation.note && <q>{m.recommendation.note}</q>}
                                </span>
                            </div>
                        )}
                        {m.body && <p>{m.body}</p>}
                    </li>
                ))}
            </ul>
            {dnd ? (
                <p className="soc-note">{name} ne souhaite pas être dérangé.</p>
            ) : (
                <form className="chat-form" onSubmit={send}>
                    <input value={text} onChange={(e) => setText(e.target.value)} maxLength={2000} placeholder="Écrire un message" aria-label="Message" />
                    <button disabled={!text.trim()}>Envoyer</button>
                </form>
            )}
            {error && <p className="soc-err" role="alert">{error}</p>}
        </section>
    );
}
