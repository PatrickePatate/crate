import { useState } from 'react';
import Browse, { type Wished } from '../components/collection/Browse';
import type { Vinyl } from '../components/collection/types';
import Chat from '../components/social/Chat';
import FriendButton, { type Relation } from '../components/social/FriendButton';
import Layout from '../components/Layout';
import ProfileCard, { type Card } from '../components/profile/ProfileCard';

export default function Friend({ friend, handle, dnd, relation, card, vinyls, wishes, owned, collections, memberships }: { friend: string; handle: string; dnd: boolean; relation: Relation; card: Card; vinyls: Vinyl[]; wishes: Wished[]; owned: number[]; collections: { id: number; name: string; count: number }[]; memberships: Record<string, number[]> }) {
    const [tab, setTab] = useState<'collection' | 'chat'>(() => (new URLSearchParams(window.location.search).get('tab') === 'chat' ? 'chat' : 'collection'));

    return (
        <Layout title={friend} extra={friend}>
            <ProfileCard card={card} actions={<FriendButton handle={handle} relation={relation} />} />
            {relation === 'friends' && (
                <nav className="cx cx-page friend-tabs" role="tablist" aria-label={`Pages de ${friend}`}>
                    <button type="button" role="tab" aria-selected={tab === 'collection'} onClick={() => setTab('collection')}>Collection</button>
                    <button type="button" role="tab" aria-selected={tab === 'chat'} onClick={() => setTab('chat')}>Discussion</button>
                </nav>
            )}
            {relation === 'friends' && tab === 'chat' ? (
                <Chat handle={handle} name={friend} dnd={dnd} />
            ) : (
                <Browse vinyls={vinyls} wishes={wishes} owned={owned} collections={collections} memberships={memberships} signedIn />
            )}
        </Layout>
    );
}
