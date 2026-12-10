import { router } from '@inertiajs/react';
import { useState } from 'react';

import '../../../css/library.css';
import { JobBar, useJob } from './Progress';

/** Settings card: import a public Discogs collection, export mine. */
export default function ImportCard() {
    const [username, setUsername] = useState('');
    const [round, setRound] = useState(0);
    const [busy, setBusy] = useState(false);
    const job = useJob('collection', round, () => router.reload());
    const running = job?.status === 'running';

    function start(e: React.FormEvent) {
        e.preventDefault();
        setBusy(true);
        router.post('/imports/discogs', { username }, { preserveScroll: true, onSuccess: () => setRound((r) => r + 1), onFinish: () => setBusy(false) });
    }

    return (
        <section>
            <div className="sec-head">
                <h2>Importer depuis Discogs</h2>
            </div>
            <p className="note">Entre ton nom d’utilisateur Discogs : les disques de ta collection publique qui ne sont pas encore ici sont ajoutés, avec leurs pochettes. Cela prend environ une seconde par disque.</p>
            <form className="lib-row" onSubmit={start}>
                <input value={username} onChange={(e) => setUsername(e.target.value)} placeholder="Nom d’utilisateur Discogs" aria-label="Nom d’utilisateur Discogs" autoComplete="off" required />
                <button disabled={busy || running || !username.trim()}>Importer</button>
            </form>
            <JobBar job={job} noun="disques" />

            <div className="sec-head">
                <h2>Exporter ma collection</h2>
            </div>
            <p className="note">Tous les champs de tes disques : tags, collections, prix estimés.</p>
            <div className="lib-row">
                <a className="btn secondary" href="/export.csv" download>CSV</a>
                <a className="btn secondary" href="/export.json" download>JSON</a>
            </div>
        </section>
    );
}
