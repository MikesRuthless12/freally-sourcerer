// The EULA form's words in the person's language: the fleet's `eula-*`
// messages (File Manager's, `EULA_WORDS` in the kit's core) from each locale.
// The form itself is the kit's (`src/eula-kit/`), never drawn here.

import type { EulaWords } from "../eula-kit/core/eula.js";
import { t } from "./i18n/t";

export function eulaWords(version?: string): EulaWords {
  return {
    title: t("eula-title"),
    version: version ? t("eula-version", { version }) : undefined,
    intro: t("eula-intro"),
    scrollHint: t("eula-scroll-hint"),
    thanks: t("eula-thanks"),
    agree: t("eula-agree"),
    decline: t("eula-decline"),
    close: t("about-close"),
  };
}
