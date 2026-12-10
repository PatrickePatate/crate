import { Cover, initials } from '../collection/ui';
import type { Vinyl } from '../collection/types';

export interface Card {
    name: string;
    handle: string | null;
    bio: string | null;
    avatar: string | null;
    live: { artist: string; title: string; album: string | null; source: string } | null;
    listening: { vinyl: Vinyl; played_at: string } | null;
    shelves: { id: number; name: string; items: { vinyl: Vinyl; note: string | null }[] }[];
}

const LIVE_MINUTES = 30;

function since(iso: string) {
    const minutes = Math.max(0, Math.round((Date.now() - new Date(iso).getTime()) / 60000));
    if (minutes < 60) return `il y a ${minutes} min`;
    if (minutes < 60 * 24) return `il y a ${Math.round(minutes / 60)} h`;
    return `il y a ${Math.round(minutes / 1440)} j`;
}

/** En-tête d'un profil : photo, bio, écoute en cours et shelves mises en avant. */
export default function ProfileCard({ card, actions }: { card: Card; actions?: React.ReactNode }) {
    const live = card.listening && Date.now() - new Date(card.listening.played_at).getTime() < LIVE_MINUTES * 60000;

    return (
        <div className="cx cx-page pf">
            <section className="pf-head" aria-label="Profil">
                {card.avatar ? <img className="pf-avatar" src={card.avatar} alt="" /> : <span className="pf-avatar" aria-hidden="true">{initials(card.name)}</span>}
                <div className="pf-id">
                    <h1>{card.name}</h1>
                    {card.handle && <p className="pf-handle">@{card.handle}</p>}
                    {card.bio && <p className="pf-bio">{card.bio}</p>}
                    {actions && <div className="pf-actions">{actions}</div>}
                </div>
                {card.live ? (
                    <div className="pf-now live">
                        <span className="pf-now-text">
                            <small>En écoute</small>
                            <b>{card.live.title}</b>
                            <span>{card.live.artist}</span>
                        </span>
                    </div>
                ) : (
                    card.listening && (
                    <div className={live ? 'pf-now live' : 'pf-now'}>
                        <span className="pf-now-cover">
                            <Cover src={card.listening.vinyl.cover_path} name={card.listening.vinyl.artist} />
                        </span>
                        <span className="pf-now-text">
                            <small>{live ? 'En écoute' : `Dernière écoute · ${since(card.listening.played_at)}`}</small>
                            <b>{card.listening.vinyl.title}</b>
                            <span>{card.listening.vinyl.artist}</span>
                        </span>
                    </div>
                    )
                )}
            </section>

            {card.shelves.map((shelf) => (
                <section key={shelf.id} className="pf-shelf" aria-label={shelf.name}>
                    <h2>{shelf.name}</h2>
                    <ul>
                        {shelf.items.map(({ vinyl, note }) => (
                            <li key={vinyl.id}>
                                <span className="cx-sleeve">
                                    <Cover src={vinyl.cover_path} name={vinyl.artist} />
                                </span>
                                <b>{vinyl.title}</b>
                                <span>{vinyl.artist}</span>
                                {note && <q>{note}</q>}
                            </li>
                        ))}
                    </ul>
                </section>
            ))}
        </div>
    );
}
