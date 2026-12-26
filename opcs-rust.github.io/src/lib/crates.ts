import generated from './generated/crates.json';

export type Crate = {
	name: string;
	path: string;
	purpose: string;
	version: string;
	rustVersion: string;
};

// Crates in display order; any crate not named here still appears, at the end.
const ORDER = ['opcs', 'opcs-core', 'opcs-cli', 'opcs-fake'];

const rank = (name: string) => {
	const i = ORDER.indexOf(name);
	return i === -1 ? ORDER.length : i;
};

export const crates: Crate[] = [...(generated as Crate[])].sort(
	(a, b) => rank(a.name) - rank(b.name) || a.name.localeCompare(b.name)
);

export const WORKSPACE_VERSION = crates[0]?.version ?? '0.5.1';
export const WORKSPACE_MSRV = crates[0]?.rustVersion ?? '1.99';
