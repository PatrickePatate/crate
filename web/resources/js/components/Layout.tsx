import { Form, Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import { IconCheck, IconDisc, IconDownload, IconHeart, IconLogout, IconSettings, IconUsers, Vinyl } from './ui';

export function useToast(): [string | null, (text: string) => void] {
    const [text, setText] = useState<string | null>(null);
    useEffect(() => {
        if (!text) return;
        const timer = setTimeout(() => setText(null), 3000);
        return () => clearTimeout(timer);
    }, [text]);
    return [text, setText];
}

const NAV: { href: string; label: string; Icon: typeof IconDisc; headerOnly?: boolean }[] = [
    { href: '/', label: 'Collection', Icon: IconDisc },
    { href: '/wishlist', label: 'Envies', Icon: IconHeart },
    { href: '/friends', label: 'Potes', Icon: IconUsers },
    { href: '/stats', label: 'Stats', Icon: IconDisc, headerOnly: true },
    { href: '/install', label: 'Installer', Icon: IconDownload, headerOnly: true },
    { href: '/settings', label: 'Réglages', Icon: IconSettings },
];

export default function Layout({ title, extra, children }: { title: string; extra?: ReactNode; children: ReactNode }) {
    const page = usePage();
    const { toast } = page.flash;
    const theme = String(page.props.theme ?? 'jazz');
    useEffect(() => {
        document.documentElement.dataset.theme = theme;
    }, [theme]);
    const [text, show] = useToast();
    useEffect(() => {
        if (typeof toast === 'string') show(toast);
    }, [toast, show]);

    const path = page.url.split('?')[0];
    const active = (href: string) => (href === '/' ? path === '/' : path.startsWith(href));

    return (
        <>
            <Head title={title} />
            <header className="app">
                <div className="top">
                    <Link href="/" className="brand">
                        <Vinyl size={26} />
                        Crate {extra && <small>{extra}</small>}
                    </Link>
                    <nav className="navlinks" aria-label="Navigation">
                        {NAV.map((n) => (
                            <Link key={n.href} href={n.href} aria-current={active(n.href) ? 'page' : undefined}>
                                {n.label}
                                {n.href === '/friends' && Number(page.props.friend_requests) > 0 && <span className="badge accent">{String(page.props.friend_requests)}</span>}
                            </Link>
                        ))}
                    </nav>
                    <Form action="/logout" method="post">
                        <button className="icon-btn" title="Déconnexion" aria-label="Déconnexion">
                            <IconLogout />
                        </button>
                    </Form>
                </div>
            </header>
            <main>{children}</main>
            <nav className="tabbar" aria-label="Navigation mobile">
                {NAV.filter((n) => !n.headerOnly).map(({ href, label, Icon }) => (
                    <Link key={href} href={href} aria-current={active(href) ? 'page' : undefined}>
                        <Icon size={22} />
                        {label}
                    </Link>
                ))}
            </nav>
            {text && (
                <div className="toast" role="status" key={text}>
                    <IconCheck />
                    {text}
                </div>
            )}
        </>
    );
}
