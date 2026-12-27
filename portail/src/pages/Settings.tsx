import { PageHead } from '@components/PageHead';
import { SettingsMachine } from '@features/settings/components/SettingsMachine';
import { SettingsWorkspace } from '@features/settings/components/SettingsWorkspace';
import { t } from '@locales/fr';
export default function Settings() { return <div className="flex max-w-3xl flex-col gap-12"><div className="-mb-12"><PageHead title={t.settings.title} /></div><SettingsWorkspace /><SettingsMachine /></div>; }
