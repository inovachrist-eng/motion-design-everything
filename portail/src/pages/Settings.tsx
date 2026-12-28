import { PageHead } from '@components/PageHead';
import { SettingsMachine } from '@features/settings/components/SettingsMachine';
import { SettingsPreferences } from '@features/settings/components/SettingsPreferences';
import { SettingsWorkspace } from '@features/settings/components/SettingsWorkspace';
import { t } from '@locales/index';
export default function Settings() { return <><PageHead title={t.settings.title} /><div className="flex flex-col gap-16"><SettingsPreferences /><SettingsWorkspace /><SettingsMachine /></div></>; }
