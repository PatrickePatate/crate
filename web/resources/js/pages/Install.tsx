import { useState } from 'react';

import Layout from '../components/Layout';

interface Asset {
    name: string;
    url: string;
}

interface Props {
    version: string | null;
    server_url: string;
    releases_url: string;
    windows: Asset[];
    macos: Asset[];
    linux: Asset[];
}

type Os = 'windows' | 'macos' | 'linux';

const LABELS: Record<Os, string> = { windows: 'Windows', macos: 'macOS', linux: 'Linux' };

const NOTES: Record<Os, string> = {
    windows: 'Lance l’installateur. Si SmartScreen bloque : « Informations complémentaires » → « Exécuter quand même ».',
    macos: 'Ouvre le .dmg et glisse Crate dans Applications. Premier lancement : clic droit → Ouvrir (app non signée).',
    linux: '.deb pour Debian/Ubuntu (sudo apt install ./Crate_*.deb), .rpm pour Fedora, ou l’AppImage (chmod +x puis lancer).',
};

function detect(): Os {
    const ua = navigator.userAgent;
    if (/Windows/i.test(ua)) return 'windows';
    if (/Mac OS X|Macintosh/i.test(ua) && !/iPhone|iPad/i.test(ua)) return 'macos';
    return 'linux';
}

export default function Install(props: Props) {
    const [os, setOs] = useState<Os>(detect);
    const assets = props[os];

    return (
        <Layout title="Installer Crate">
            <div className="panel">
                <section>
                    <h2>Crate pour ton ordinateur</h2>
                    <p className="note">
                        Ta collection au bout d’un raccourci clavier, avec la lecture Spotify.
                        {props.version && ` Version ${props.version}.`}
                    </p>
                    <div className="row" role="tablist">
                        {(Object.keys(LABELS) as Os[]).map((o) => (
                            <button key={o} role="tab" aria-selected={o === os} className={o === os ? '' : 'ghost'} style={{ flex: 1 }} onClick={() => setOs(o)}>
                                {LABELS[o]}
                            </button>
                        ))}
                    </div>
                    {assets.length ? (
                        <ul className="results">
                            {assets.map((a) => (
                                <li key={a.url} style={{ cursor: 'auto' }}>
                                    <div style={{ flex: 1, minWidth: 0 }}>
                                        <b style={{ wordBreak: 'break-all' }}>{a.name}</b>
                                    </div>
                                    <a href={a.url}>
                                        <button>Télécharger</button>
                                    </a>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className="note">
                            Pas encore de paquet {LABELS[os]} publié : voir <a href={props.releases_url}>les versions sur GitHub</a>.
                        </p>
                    )}
                    <p className="note">{NOTES[os]}</p>
                </section>
                <section>
                    <h2>Brancher ta collection</h2>
                    <ol style={{ listStyle: 'decimal', paddingLeft: 20, display: 'grid', gap: 6 }}>
                        <li style={{ display: 'list-item' }}>Ouvre Crate avec son raccourci (Super+Alt+V par défaut), puis la palette.</li>
                        <li style={{ display: 'list-item' }}>
                            « Réglages : serveur Crate » : adresse <code>{props.server_url}</code>.
                        </li>
                        <li style={{ display: 'list-item' }}>
                            Colle ton jeton (page <a href="/settings">Réglages</a> → « Créer mon jeton »).
                        </li>
                        <li style={{ display: 'list-item' }}>Spotify se connecte avec l’app du serveur : rien à créer de ton côté.</li>
                    </ol>
                </section>
            </div>
        </Layout>
    );
}
