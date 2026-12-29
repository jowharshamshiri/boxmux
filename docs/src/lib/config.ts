
import type { NavItem, SocialLink } from "$lib/types/nav";

import {
    Boxes,
    Paintbrush,
    Workflow,
    Zap
} from 'lucide-svelte';
import type { Feature, PromoConfig, SiteConfig } from "./types/config";


// Where the documentation is served.
export const docsUrl = 'https://docs.bahramj.com/boxmux/';

export const siteConfig: SiteConfig = {
    title: 'BoxMux',
    description:
        'A YAML-driven terminal UI framework for CLI applications and dashboards.',
    github: 'https://github.com/jowharshamshiri/boxmux',
    npm: 'boxmux',

    quickLinks: [
        { title: 'Configuration', href: `${docsUrl}configuration/` },
        { title: 'User Guide', href: `${docsUrl}user-guide/` },
        { title: 'API Reference', href: `${docsUrl}api/` },
        { title: 'PTY Features', href: `${docsUrl}pty-features/` }
    ],
    logo: '/logo.svg',
    logoDark: '/logo-white.svg',
};


export let navItems: NavItem[] = [
    {
        title: 'Docs',
        href: docsUrl
    },

];

export let socialLinks: SocialLink[] = [
    {
        title: 'GitHub',
        href: 'https://github.com/jowharshamshiri/boxmux',
        icon: 'github'
    },
];


export const features: Feature[] = [
    {
        icon: Boxes,
        title: 'YAML Configuration',
        description: 'Define terminal interfaces using YAML files with nested box layouts, menus, and content'
    },
    {
        icon: Workflow,
        title: 'Script Execution',
        description: 'Run shell scripts once or on an interval, stream their output and send it to any box'
    },
    {
        icon: Paintbrush,
        title: 'PTY Support',
        description: 'Pseudo-terminal integration for running interactive programs like vim, htop, and SSH'
    },
    {
        icon: Zap,
        title: 'Socket Remote Control',
        description: 'Control a running BoxMux from scripts and the command line through its control socket'
    }
];

export let promoConfig: PromoConfig = {
    title: 'Get BoxMux',
    description: 'Signed archives and packages of the newest release, and the notes of every version.',
    ctaText: 'Downloads',
    ctaLink: 'https://bahramj.com/products/boxmux/'
};
