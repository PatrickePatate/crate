import { router } from '@inertiajs/react';

export type Relation = 'none' | 'friends' | 'sent' | 'received';

/** Demande, annulation, réponse ou retrait selon l'état de l'amitié. */
export default function FriendButton({ handle, relation }: { handle: string; relation: Relation }) {
    const url = `/friends/${handle}`;
    const add = () => router.post(url, {}, { preserveScroll: true });
    const drop = () => router.delete(url, { preserveScroll: true });

    if (relation === 'friends') return <button type="button" className="ghost sm" onClick={drop}>Retirer des potes</button>;
    if (relation === 'sent') return <button type="button" className="ghost sm" onClick={drop}>Demande envoyée · annuler</button>;
    if (relation === 'received')
        return (
            <>
                <button type="button" className="sm" onClick={add}>Accepter</button>
                <button type="button" className="ghost sm" onClick={drop}>Refuser</button>
            </>
        );
    return <button type="button" className="sm" onClick={add}>Ajouter en pote</button>;
}
