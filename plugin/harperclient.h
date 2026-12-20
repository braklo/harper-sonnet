/* Sonnet client exposing Harper. SPDX-License-Identifier: Apache-2.0 */
#ifndef HARPERCLIENT_H
#define HARPERCLIENT_H

#include "client_p.h"

class HarperClient : public Sonnet::Client
{
    Q_OBJECT
    Q_INTERFACES(Sonnet::Client)
    Q_PLUGIN_METADATA(IID "org.kde.sonnet.Client")
public:
    explicit HarperClient(QObject *parent = nullptr);

    // Above Hunspell (40) and below Voikko (50): without defaultClient in
    // ~/.config/KDE/Sonnet.conf, Sonnet uses Harper for every language it
    // offers. defaultClient=Hunspell still picks Hunspell.
    int reliability() const override
    {
        return 45;
    }

    Sonnet::SpellerPlugin *createSpeller(const QString &language) override;
    QStringList languages() const override;
    QString name() const override
    {
        return QStringLiteral("Harper");
    }
};

#endif
