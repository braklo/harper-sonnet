/* SPDX-License-Identifier: Apache-2.0 */
#include "harperclient.h"
#include "harperdict.h"

Q_LOGGING_CATEGORY(SONNET_HARPER, "kf.sonnet.clients.harper", QtWarningMsg)

HarperClient::HarperClient(QObject *parent)
    : Client(parent)
{
}

QStringList HarperClient::languages() const
{
    // en_US and, for every installed plugin (harper-<id>.wasm), the codes of
    // its language that Sonnet has trigrams for. For any other code (en_GB,
    // de_AT, ...) Sonnet's language guessing asks the spellers themselves,
    // which would make every KDE application load that Harper dictionary;
    // those codes stay with Hunspell. The list is made in src/lib.rs.
    QStringList offered;
    size_t len = 0;
    if (uint8_t *out = harper_sonnet_languages(&len)) {
        offered = QString::fromUtf8(reinterpret_cast<const char *>(out), qsizetype(len)).split(QLatin1Char('\n'), Qt::SkipEmptyParts);
        harper_sonnet_string_free(out, len);
    }
    qCDebug(SONNET_HARPER) << "Offered languages:" << offered;
    return offered;
}

Sonnet::SpellerPlugin *HarperClient::createSpeller(const QString &language)
{
    HarperSpeller *speller = harper_sonnet_new(language.toUtf8().constData());
    if (!speller) {
        qCDebug(SONNET_HARPER) << "No speller for" << language;
        return nullptr;
    }
    qCDebug(SONNET_HARPER) << "Created speller for" << language;
    return new HarperDict(language, speller);
}
