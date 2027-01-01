<div align="center">

<p><img src="../icons/128.png" width="72" alt="Icona di Sweet Spot"></p>

# Installare Sweet Spot

[English](install.md) · **Italiano** · [← README](../README.it.md)

</div>

Questa pagina parla dell'estensione per browser. Per tutti i programmi del computer c'è l'[app](desktop.it.md#installazione).

Scarica il pacchetto per il tuo browser dall'[ultima release](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest).

| Browser | Pacchetto | Resta installata? |
|---|---|---|
| [Chrome, Edge, Brave, Opera, Vivaldi](#chrome-edge-brave-opera-vivaldi) | `sweet-spot-<versione>-chrome.zip` | Sì |
| [Firefox](#firefox) | `sweet-spot-<versione>-firefox.xpi` | **No**, va ricaricata a ogni riavvio |
| [Firefox Developer Edition, Nightly, ESR](#firefox-developer-edition-nightly-esr) | `sweet-spot-<versione>-firefox.xpi` | Sì, dopo aver messo `xpinstall.signatures.required` su `false` |
| [Safari](#safari) | | Non supportato |

Sweet Spot non è in nessun negozio di estensioni, quindi non si aggiorna da sola.

**Poi:** [Primi passi](#primi-passi) · [Cosa chiede l'estensione](#cosa-chiede-lestensione) · [Spostare le impostazioni](#spostare-le-impostazioni) · [Controllare il file scaricato](#controllare-il-file-scaricato) · [Se qualcosa non va](#se-qualcosa-non-va) · [Rimuoverla](#rimuoverla)

## Chrome, Edge, Brave, Opera, Vivaldi

Questi browser hanno lo stesso motore e usano lo stesso pacchetto. Serve una versione basata su Chromium 116 o successivo.

1. Estrai il pacchetto. Ottieni una cartella `sweet-spot`. Mettila dove può restare: **se la cancelli o la sposti, l'estensione smette di funzionare.**
2. Apri la pagina delle estensioni. Scrivi l'indirizzo nella barra:

   | Browser | Indirizzo |
   |---|---|
   | Chrome | `chrome://extensions` |
   | Edge | `edge://extensions` |
   | Brave | `brave://extensions` |
   | Opera | `opera://extensions` |
   | Vivaldi | `vivaldi://extensions` |

3. Attiva la **Modalità sviluppatore**.
4. Premi **Carica estensione non pacchettizzata** (in alcuni browser il nome cambia di poco) e scegli la cartella `sweet-spot`.
5. Fissa l'icona dal menu delle estensioni (il pezzo di puzzle), così resta a portata di mano.

Ogni tanto il browser può ricordarti che la modalità sviluppatore è attiva. È normale per le estensioni installate così.

**Aggiornare.** Sostituisci il contenuto della stessa cartella con la nuova versione, poi premi la freccia di ricarica sul riquadro di Sweet Spot. Se la cartella resta allo stesso posto, le impostazioni si conservano.

## Firefox

Serve Firefox 140 o successivo, su computer.

> [!IMPORTANT]
> **Questo pacchetto non è firmato da Mozilla.** Il Firefox normale installa in modo permanente solo [componenti firmati](https://support.mozilla.org/kb/add-on-signing-in-firefox), quindi per ora Sweet Spot si può caricare solo come componente temporaneo. **Firefox lo rimuove, con le sue impostazioni, ogni volta che si chiude.**

1. Apri `about:debugging#/runtime/this-firefox`.
2. Premi **Carica componente aggiuntivo temporaneo…** e scegli il file `.xpi`.
3. Fissa l'icona dal menu delle estensioni (il pezzo di puzzle).

**Conservare le impostazioni.** Prima di chiudere Firefox premi **Esporta** nel pannello. Dopo aver ricaricato il componente, premi **Importa**. Una scelta fissata su una scheda va reimpostata.

**Aggiornare.** Carica il nuovo `.xpi` allo stesso modo.

## Firefox Developer Edition, Nightly, ESR

Queste edizioni possono installare in modo permanente componenti non firmati. L'impostazione vale per tutti i componenti, quindi installa solo file di cui ti fidi.

1. Scrivi `about:config` nella barra degli indirizzi, premi Invio e accetta l'avviso.
2. Cerca `xpinstall.signatures.required`. Se c'è scritto **true**, premi l'interruttore a destra finché non diventa **false**.
3. Apri `about:addons`, premi l'ingranaggio, scegli **Installa componente aggiuntivo da file…** e seleziona il file `.xpi`.

**Aggiornare.** Installa il nuovo `.xpi` sopra il vecchio. Le impostazioni restano.

## Safari

Non è supportato, per due motivi:

- Sweet Spot ha bisogno dell'audio della pagina, e Safari non lo fornisce per molti player in streaming. Il [difetto di WebKit](https://bugs.webkit.org/show_bug.cgi?id=180696) è ancora aperto.
- Senza un account sviluppatore Apple a pagamento, Safari [rimuove queste estensioni](https://developer.apple.com/documentation/safariservices/running-your-safari-web-extension) dopo 24 ore o alla chiusura.

Su Mac usa Chrome o Firefox.

## Telefoni e tablet

Non supportati.

## Primi passi

1. Apri una pagina con audio, premi l'icona e poi **Attiva**.
2. Scegli la **Periferica di uscita**.
3. Se hai più di due casse, [imposta il numero di canali](../README.it.md#imposta-il-numero-di-canali) nel sistema.
4. La [guida](guide.it.md) spiega ogni comando.

## Cosa chiede l'estensione

| Permesso | Perché |
|---|---|
| `activeTab`, `scripting` | Per raggiungere l'audio della scheda quando premi l'icona |
| `storage` | Per ricordare impostazioni, preset, siti e calibrazione nel browser |
| `tabCapture`, `offscreen` (browser Chromium) | Per la **Cattura scheda**, dove l'accesso diretto non funziona |
| `sessions` (Firefox) | Per conservare la scelta fissata su una scheda quando la sessione viene ripristinata |
| Accesso ai siti | Mai all'installazione. Solo se chiedi l'[avvio automatico](guide.it.md#permessi-per-lavvio-automatico) o i player incorporati |

Il suono resta nel browser. L'estensione non ha un server, non raccoglie nulla e non contatta nessuno.

## Spostare le impostazioni

**Esporta** nel pannello salva impostazioni, preset, siti e calibrazione in `sweet-spot.json`. **Importa** lo carica in un altro browser, o nell'[app per computer](desktop.it.md#le-tue-impostazioni). Sostituisce ciò che c'è. L'accesso ai siti va comunque consentito di nuovo.

## Controllare il file scaricato

Accanto a ogni file la [pagina delle release](https://github.com/KonjikiNoYami1991/SweetSpot/releases) mostra la sua [impronta SHA-256](https://github.blog/changelog/2025-06-03-releases-now-expose-digests-for-release-assets/). Se quella che calcoli è uguale, il file è arrivato intatto.

| Sistema | Comando |
|---|---|
| Windows (PowerShell) | `Get-FileHash <file>` |
| macOS | `shasum -a 256 <file>` |
| Linux | `sha256sum <file>` |

## Se qualcosa non va

| Problema | Prova |
|---|---|
| "Il file manifest è mancante" | Scegli la cartella che contiene `manifest.json`, non quella sopra né lo zip |
| Firefox dice che il componente è danneggiato o non verificato | Stai usando l'installazione normale. Segui i passi di [Firefox](#firefox) qui sopra |
| L'estensione è sparita da Firefox | Era caricata come temporanea. [Ricaricala](#firefox), o usa la [Developer Edition](#firefox-developer-edition-nightly-esr) |
| In Chrome l'estensione non funziona più | La cartella è stata spostata o cancellata. Rimettila al suo posto e premi la freccia di ricarica |
| `Alt+Shift+B` non fa nulla | Un altro programma o un'altra estensione usa quei tasti: [cambiali](guide.it.md#confronto-ab) |
| Il pannello si apre ma non si sente nulla | Ricarica la pagina, poi guarda i [Messaggi](guide.it.md#messaggi) |

## Rimuoverla

Browser Chromium: premi **Rimuovi** sul riquadro, poi cancella la cartella. Firefox: toglila da `about:addons`, o chiudi Firefox se era temporanea.
