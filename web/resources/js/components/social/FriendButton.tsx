import { router } from '@inertiajs/react';

export type Relation = 'none' | 'friends' | 'sent' | 'received';

/** Demande, annulation, réponse ou retrait selon l'état de l'amitié. */
export default function FriendButton({ handle, relation }: { handle: string; relation: Relation }) {
    const url = `/friends/${handle}`;
    const add = () => router.post(url, {}, { preserveScroll: true });
    const drop = () => router.delete(url, { preserveScroll: true });

    if (relation === 'friends') return <button type="button" onClick={drop}>Retirer des potes</button>;
    if (relation === 'sent') return <button type="button" onClick={drop}>Demande envoyée (annuler)</button>;
    if (relation === 'received')
        return (
            <>
                <button type="button" onClick={add}>Accepter</button>
                <button type="button" onClick={drop}>Refuser</button>
            </>
        );
    return <button type="button" onClick={add}>Ajouter en pote</button>;
}
