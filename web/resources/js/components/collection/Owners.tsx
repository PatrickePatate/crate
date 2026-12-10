import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

interface Owner {
    name: string;
    handle: string;
}

/** "Aussi chez : X, Y" for one of my records. */
export default function Owners({ vinylId }: { vinylId: number }) {
    const [owners, setOwners] = useState<Owner[]>([]);
    useEffect(() => {
        let live = true;
        fetch(`/vinyls/${vinylId}/owners`, { headers: { Accept: 'application/json' } })
            .then((r) => (r.ok ? r.json() : []))
            .then((o: Owner[]) => live && setOwners(o))
            .catch(() => {});
        return () => {
            live = false;
        };
    }, [vinylId]);

    if (!owners.length) return null;
    return (
        <p className="soc-note">
            Aussi chez :{' '}
            {owners.map((o, i) => (
                <span key={o.handle}>
                    {i > 0 && ', '}
                    <Link href={`/friends/${o.handle}`}>{o.name}</Link>
                </span>
            ))}
        </p>
    );
}
