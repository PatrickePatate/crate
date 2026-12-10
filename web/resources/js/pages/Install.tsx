import { useState } from 'react';

import Layout from '../components/Layout';
import { CopyButton, IconApple, IconDownload, IconLinux, IconWindows } from '../components/ui';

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

const ICONS = { windows: IconWindows, macos: IconApple, linux: IconLinux };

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
                <h1>Crate pour ton ordinateur</h1>
                <section>
                    <p className="note">
                        Ta collection au bout d’un raccourci clavier, avec la lecture Spotify.
                        {props.version && <> <span className="badge accent">v{props.version.replace(/^v/, "")}</span></>}
                    </p>
                    <div className="seg" role="tablist" aria-label="Système">
                        {(Object.keys(LABELS) as Os[]).map((o) => {
                            const Icon = ICONS[o];
                            return (
                                <button key={o} type="button" role="tab" aria-selected={o === os} onClick={() => setOs(o)}>
                                    <Icon />
                                    {LABELS[o]}
                                </button>
                            );
                        })}
                    </div>
                    {assets.length ? (
                        <div style={{ display: 'grid', gap: 8 }}>
                            {assets.map((a) => (
                                <div className="dl-card" key={a.url}>
                                    <span className="ico"><IconDownload /></span>
                                    <span>{a.name}</span>
                                    <a href={a.url} className="btn sm">Télécharger</a>
                                </div>
                            ))}
                        </div>
                    ) : (
                        <p className="note">
                            Pas encore de paquet {LABELS[os]} publié : voir <a href={props.releases_url}>les versions sur GitHub</a>.
                        </p>
                    )}
                    <p className="help">{NOTES[os]}</p>
                </section>
                <section>
                    <h2>Brancher ta collection</h2>
                    <ol className="stepper">
                        <li>Ouvre Crate avec son raccourci (Super+Alt+V par défaut), puis la palette.</li>
                        <li>
                            « Réglages : serveur Crate », adresse <code>{props.server_url}</code> <CopyButton text={props.server_url} />
                        </li>
                        <li>
                            Colle ton jeton (page <a href="/settings">Réglages</a> → « Créer mon jeton »).
                        </li>
                        <li>Spotify se connecte avec l’app du serveur : rien à créer de ton côté.</li>
                    </ol>
                </section>
                <section>
                    <h2>Apporter tes propres clés</h2>
                    <p className="help">Crate n’embarque aucune clé : Spotify et Deezer passent par ton app développeur.</p>
                    <h3>Spotify (Premium requis pour la lecture)</h3>
                    <ol className="stepper">
                        <li>
                            Crée une app sur <a href="https://developer.spotify.com/dashboard">developer.spotify.com/dashboard</a> (API : Web API).
                        </li>
                        <li>
                            Redirect URI : <code>http://127.0.0.1:43821/callback</code> <CopyButton text="http://127.0.0.1:43821/callback" />
                        </li>
                        <li>Copie le Client ID (aucun secret). Si le serveur a déjà le sien, tu n’as rien à faire ; sinon colle-le dans la palette : « Réglages : Spotify Client ID ».</li>
                        <li>Tant que l’app est en mode développement, l’admin doit t’ajouter dans « User Management ».</li>
                    </ol>
                    <h3>Deezer (par utilisateur)</h3>
                    <ol className="stepper">
                        <li>
                            Crée une app sur <a href="https://developers.deezer.com/myapps">developers.deezer.com/myapps</a>.
                        </li>
                        <li>
                            Redirect URI : <code>http://127.0.0.1:43822/callback</code> <CopyButton text="http://127.0.0.1:43822/callback" /> (l’URI exacte est indiquée dans les réglages de l’app).
                        </li>
                        <li>Colle l’Application ID et la Secret key dans les réglages de l’app de bureau. La clé secrète reste sur ton ordinateur, jamais envoyée au serveur.</li>
                    </ol>
                    <p className="help">Deezer permet de relier et d’ouvrir les albums, pas de piloter la lecture à distance.</p>
                </section>
            </div>
        </Layout>
    );
}
