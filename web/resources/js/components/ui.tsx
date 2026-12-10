import { type ReactNode, useState } from 'react';

type P = { size?: number };
const svg = (size: number, children: ReactNode) => (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        {children}
    </svg>
);

export const Vinyl = ({ size = 24 }: P) => (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="11" fill="currentColor" />
        <circle cx="12" cy="12" r="7.5" fill="none" stroke="var(--bg)" strokeOpacity=".35" strokeWidth=".7" />
        <circle cx="12" cy="12" r="4" fill="var(--bg)" />
        <circle cx="12" cy="12" r="1" fill="currentColor" />
        <path d="M12 3a9 9 0 0 1 8.5 6" fill="none" stroke="var(--bg)" strokeOpacity=".5" strokeWidth="1" strokeLinecap="round" />
    </svg>
);
export const IconDisc = ({ size = 20 }: P) => svg(size, <><circle cx="12" cy="12" r="9" /><circle cx="12" cy="12" r="2.5" /></>);
export const IconHeart = ({ size = 20 }: P) => svg(size, <path d="M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.600-7 10-7 10Z" />);
export const IconUsers = ({ size = 20 }: P) => svg(size, <><circle cx="9" cy="8" r="3.5" /><path d="M2.500 20c0-3.600 2.900-6 6.500-6s6.500 2.400 6.500 6M16 4.600A3.500 3.500 0 0 1 16 11M18 14.500c2 .8 3.500 2.600 3.500 5.500" /></>);
export const IconDownload = ({ size = 20 }: P) => svg(size, <><path d="M12 4v11m0 0-4-4m4 4 4-4" /><path d="M5 19h14" /></>);
export const IconSettings = ({ size = 20 }: P) => svg(size, <><circle cx="12" cy="12" r="3" /><path d="M12 2v3M12 19v3M4.2 4.2l2.1 2.1M17.7 17.7l2.1 2.1M2 12h3M19 12h3M4.2 19.8l2.1-2.1M17.7 6.3l2.1-2.1" /></>);
export const IconLogout = ({ size = 18 }: P) => svg(size, <><path d="M9 4H5a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h4" /><path d="m16 8 4 4-4 4M20 12H9" /></>);
export const IconCopy = ({ size = 16 }: P) => svg(size, <><rect x="8" y="8" width="12" height="12" rx="2" /><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" /></>);
export const IconCheck = ({ size = 16 }: P) => svg(size, <path d="m5 12 5 5 9-10" />);
export const IconKey = ({ size = 20 }: P) => svg(size, <><circle cx="8" cy="15" r="4" /><path d="m11 12 9-9m-3 3 3 3" /></>);
export const IconPalette = ({ size = 20 }: P) => svg(size, <><path d="M12 3a9 9 0 1 0 0 18c1.4 0 2-1 1.5-2-.6-1.2.2-2.5 1.6-2.5H17a4 4 0 0 0 4-4C21 6.6 17 3 12 3Z" /><circle cx="7.5" cy="11" r="1" /><circle cx="10" cy="7.5" r="1" /><circle cx="15" cy="7.5" r="1" /></>);
export const IconMail = ({ size = 20 }: P) => svg(size, <><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m3 7 9 6 9-6" /></>);
export const IconWindows = ({ size = 18 }: P) => svg(size, <><path d="M3 5.5 11 4v7H3zM13 3.7 21 2.5V11h-8zM3 13h8v7l-8-1.5zM13 13h8v8.5l-8-1.2z" /></>);
export const IconApple = ({ size = 18 }: P) => svg(size, <><path d="M16 3c0 2-1.5 3.5-3.2 3.6C12.6 4.6 14 3 16 3Z" /><path d="M12 8c1-.8 2.5-1.2 4-.5 1.2.5 1.8 1.2 2 1.5-2.2 1.2-2.3 4.3.2 5.5-.7 2.2-2.3 5.5-4.2 5.5-1 0-1.2-.6-2-.6s-1 .6-2 .6c-2 0-4.5-3.6-4.5-7C5.5 9 8 7 10 7.5c.8.2 1.300.5 2 .5Z" /></>);
export const IconLinux = ({ size = 18 }: P) => svg(size, <><path d="M7 20c-2 0-3-1-2-2.5 1-1.5 1.5-3 1.5-5C6.5 9 8 4 12 4s5.5 5 5.5 8.5c0 2 .5 3.5 1.5 5 1 1.5 0 2.5-2 2.5" /><path d="M9.5 9.5h.01M14.5 9.5h.01M10 13c1.2 1 2.8 1 4 0" /></>);

export function CopyButton({ text, label = 'Copier' }: { text: string; label?: string }) {
    const [done, setDone] = useState(false);
    const copy = () => {
        void navigator.clipboard.writeText(text).then(() => {
            setDone(true);
            setTimeout(() => setDone(false), 1800);
        });
    };
    return (
        <button type="button" className="secondary sm" onClick={copy} aria-live="polite">
            {done ? <IconCheck /> : <IconCopy />}
            {done ? 'Copié' : label}
        </button>
    );
}
