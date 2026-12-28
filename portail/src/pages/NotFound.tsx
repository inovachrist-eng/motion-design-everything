import { ButtonLink } from '@components/Button';
import { PageHead } from '@components/PageHead';
import { t } from '@locales/index';
export default function NotFound() { return <><PageHead title={t.notFound.title} /><ButtonLink kind="main" to="/">{t.notFound.back}</ButtonLink></>; }
