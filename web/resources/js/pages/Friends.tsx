import { Link } from '@inertiajs/react';

import '../../css/social.css';
import Layout from '../components/Layout';

export default function Friends({ friends }: { friends: { name: string; handle: string; count: number }[] }) {
    return (
        <Layout title="Potes">
            <div className="panel">
                <h1>Potes</h1>
                {friends.length === 0 ? (
                    <p className="soc-empty">Personne d’autre sur ce serveur pour l’instant. Invite un ami depuis les réglages.</p>
                ) : (
                    <ul className="soc-list">
                        {friends.map((f) => (
                            <li key={f.handle}>
                                <Link href={`/friends/${f.handle}`} className="grow">
                                    <b>{f.name}</b>
                                    <span>
                                        {f.count} {f.count > 1 ? 'disques' : 'disque'}
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </Layout>
    );
}
