import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import type { CollectionGroup } from '../components/collection/types';
import Layout from '../components/Layout';
import ProfileCard, { type Card } from '../components/profile/ProfileCard';
import { IconUsers } from '../components/ui';
import '../../css/collection.css';
import '../../css/social.css';

interface Props {
    card: Card;
    collections: CollectionGroup[];
    vinyls: { id: number; artist: string; title: string; cover: string | null }[];
    notes: { collection_id: number; vinyl_id: number; note: string | null }[];
    visibility: 'public' | 'friends' | 'private';
}

function NoteField({ collection, vinyl, initial }: { collection: number; vinyl: number; initial: string }) {
    const [value, setValue] = useState(initial);
    return (
        <textarea
            rows={1}
            maxLength={300}
            value={value}
            placeholder="Un petit mot sur ce disque…"
            aria-label="Commentaire"
            onChange={(e) => setValue(e.target.value)}
            onBlur={() => value !== initial && router.put(`/collections/${collection}/notes/${vinyl}`, { note: value }, { preserveScroll: true, preserveState: true })}
        />
    );
}

export default function Profile({ card, collections, vinyls, notes, visibility }: Props) {
    const form = useForm<{ bio: string; avatar: File | null; remove_avatar: boolean }>({ bio: card.bio ?? '', avatar: null, remove_avatar: false });

    return (
        <Layout title="Mon profil">
            <div className="panel">
                <h1>Mon profil</h1>
                <section>
                    <div className="sec-head">
                        <span className="ico"><IconUsers /></span>
                        <h2>Photo et bio</h2>
                    </div>
                    <form
                        className="soc-form"
                        onSubmit={(e) => {
                            e.preventDefault();
                            form.post('/me', { forceFormData: true, preserveScroll: true, onSuccess: () => form.reset('avatar', 'remove_avatar') });
                        }}
                    >
                        <label>
                            Photo (2 Mo max)
                            <input type="file" accept="image/png,image/jpeg,image/webp,image/gif" onChange={(e) => form.setData('avatar', e.target.files?.[0] ?? null)} aria-invalid={!!form.errors.avatar} />
                        </label>
                        {form.errors.avatar && <p className="soc-err" role="alert">{form.errors.avatar}</p>}
                        {card.avatar && (
                            <label className="check">
                                <input type="checkbox" checked={form.data.remove_avatar} onChange={(e) => form.setData('remove_avatar', e.target.checked)} />
                                Retirer ma photo
                            </label>
                        )}
                        <label>
                            Bio
                            <textarea rows={3} maxLength={300} value={form.data.bio} onChange={(e) => form.setData('bio', e.target.value)} aria-invalid={!!form.errors.bio} />
                        </label>
                        {form.errors.bio && <p className="soc-err" role="alert">{form.errors.bio}</p>}
                        <button disabled={form.processing}>Enregistrer</button>
                    </form>
                </section>

                <section>
                    <div className="sec-head">
                        <h2>Shelves</h2>
                    </div>
                    <p className="note">
                        Choisis les collections à mettre en avant sur ton profil, avec un mot par disque.{' '}
                        {visibility === 'public' ? 'Ton profil est public : tout le monde les voit.' : visibility === 'friends' ? 'Ton profil est visible par tes potes.' : 'Ton profil est privé : personne ne les voit pour l’instant.'}{' '}
                        <Link href="/settings">Changer qui voit mon profil</Link>
                    </p>
                    {collections.map((c) => (
                        <div key={c.id} className="pf-edit">
                            <label className="check">
                                <input type="checkbox" checked={c.public} onChange={(e) => router.put(`/collections/${c.id}/public`, { public: e.target.checked }, { preserveScroll: true })} />
                                {c.name} <small>({c.count})</small>
                            </label>
                            {c.public && (
                                <ul>
                                    {notes
                                        .filter((n) => n.collection_id === c.id)
                                        .map((n) => {
                                            const v = vinyls.find((x) => x.id === n.vinyl_id);
                                            if (!v) return null;
                                            return (
                                                <li key={v.id}>
                                                    {v.cover ? <img src={v.cover} alt="" /> : <span className="ph" aria-hidden="true" />}
                                                    <div>
                                                        <span>
                                                            <b>{v.title}</b> · {v.artist}
                                                        </span>
                                                        <NoteField collection={c.id} vinyl={v.id} initial={n.note ?? ''} />
                                                    </div>
                                                </li>
                                            );
                                        })}
                                </ul>
                            )}
                        </div>
                    ))}
                </section>
            </div>

            <ProfileCard card={card} />
        </Layout>
    );
}
