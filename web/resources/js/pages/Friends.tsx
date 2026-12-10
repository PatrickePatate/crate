import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import '../../css/social.css';
import Layout from '../components/Layout';
import FriendButton from '../components/social/FriendButton';

interface Friend {
    name: string;
    handle: string;
    count: number;
    unread: number;
    listening: { artist: string; title: string } | null;
}
interface Request {
    name: string;
    handle: string;
    incoming: boolean;
}

export default function Friends({ friends, requests, found, q }: { friends: Friend[]; requests: Request[]; found: { name: string; handle: string }[]; q: string }) {
    const [term, setTerm] = useState(q);
    const incoming = requests.filter((r) => r.incoming);
    const sent = requests.filter((r) => !r.incoming);

    return (
        <Layout title="Potes">
            <div className="panel">
                <h1>Potes</h1>
                <form
                    className="soc-form"
                    onSubmit={(e) => {
                        e.preventDefault();
                        router.get('/friends', { q: term }, { preserveState: true });
                    }}
                >
                    <label>
                        Chercher quelqu’un (nom ou identifiant)
                        <input value={term} onChange={(e) => setTerm(e.target.value)} />
                    </label>
                </form>
                {q && (
                    <ul className="soc-list">
                        {found.length === 0 && <li>Personne trouvé.</li>}
                        {found.map((p) => (
                            <li key={p.handle}>
                                <Link href={`/friends/${p.handle}`} className="grow"><b>{p.name}</b></Link>
                                <FriendButton handle={p.handle} relation="none" />
                            </li>
                        ))}
                    </ul>
                )}
                {incoming.length > 0 && (
                    <section>
                        <h2>Demandes reçues</h2>
                        <ul className="soc-list">
                            {incoming.map((r) => (
                                <li key={r.handle}>
                                    <Link href={`/friends/${r.handle}`} className="grow"><b>{r.name}</b></Link>
                                    <FriendButton handle={r.handle} relation="received" />
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
                {sent.length > 0 && (
                    <section>
                        <h2>Demandes envoyées</h2>
                        <ul className="soc-list">
                            {sent.map((r) => (
                                <li key={r.handle}>
                                    <Link href={`/friends/${r.handle}`} className="grow"><b>{r.name}</b></Link>
                                    <FriendButton handle={r.handle} relation="sent" />
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
                <h2>Mes potes</h2>
                {friends.length === 0 ? (
                    <p className="soc-empty">Pas encore de pote. Cherche quelqu’un ci-dessus ou invite un ami depuis les réglages.</p>
                ) : (
                    <ul className="soc-list">
                        {friends.map((f) => (
                            <li key={f.handle}>
                                <Link href={`/friends/${f.handle}`} className="grow">
                                    <b>{f.name}</b>
                                    <span>
                                        {f.count} {f.count > 1 ? 'disques' : 'disque'}
                                    </span>
                                    {f.listening && (
                                        <span>
                                            En écoute : {f.listening.title} · {f.listening.artist}
                                        </span>
                                    )}
                                </Link>
                                {f.unread > 0 && <span className="badge accent">{f.unread}</span>}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </Layout>
    );
}
