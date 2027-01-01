<div align="center">

<h1><img src="docs/img/hero.it.svg" alt="Sweet Spot: ogni sorgente, su ogni cassa o cuffia"></h1>

[![Ultima release](https://img.shields.io/github/v/release/KonjikiNoYami1991/SweetSpot?label=release&color=c2410c)](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest)
[![Prove dell'estensione](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/extension.yml/badge.svg?branch=main)](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/extension.yml)
[![Prove dell'app](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/desktop.yml/badge.svg?branch=main)](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/desktop.yml)
[![Licenza: GPL v3](https://img.shields.io/badge/licenza-GPLv3-c2410c)](LICENSE)

**[Scarica](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest)** · **[Installa l'estensione](docs/install.it.md)** · **[Installa l'app](docs/desktop.it.md#installazione)** · **[Guida a ogni comando](docs/guide.it.md)**

[English](README.md) · **Italiano**

</div>

La tua musica è stereo e hai una soundbar. Il tuo film è in 5.1 e hai due casse, o solo le cuffie. Sweet Spot si mette in mezzo e fa andare d'accordo le due cose: distribuisce il suono sulle casse che hai, o lo riduce a meno canali senza perdere le voci.

Ha due forme, con lo stesso motore audio: un'**estensione per browser** e un'**app** per Windows, Linux e macOS.

<table>
<tr>
<td width="50%" align="center" valign="top"><img src="docs/desktop-main.it.png" alt="L'app che trasforma lo stereo in 5.1, con un indicatore per ogni canale"></td>
<td width="50%" align="center" valign="top"><img src="docs/guide/it/panel.png" alt="Il pannello dell'estensione che trasforma lo stereo in 7.1"></td>
</tr>
<tr>
<td align="center"><b>L'app:</b> tutti i programmi del computer</td>
<td align="center"><b>L'estensione:</b> i siti che scegli tu</td>
</tr>
</table>

> [!NOTE]
> Sweet Spot è un progetto giovane. Prima di farci affidamento guarda [cosa è stato provato](#cosa-è-stato-provato). Queste pagine descrivono la versione 0.6.3 dell'app e dell'estensione: se l'[ultima release](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest) è ancora la v0.6.0, qualcosa [non c'è ancora](#versioni).

## Indice

**Per iniziare:** [App o estensione?](#app-o-estensione) · [Installazione](#installazione) · [Scegli la periferica](#scegli-la-periferica) · [Imposta il numero di canali](#imposta-il-numero-di-canali)<br>
**Per saperne di più:** [Funzioni](#funzioni) · [Come funziona](#come-funziona) · [Avvio automatico](#avvio-automatico) · [Se arrivi da foobar2000](#se-arrivi-da-foobar2000) · [Privacy](#privacy)<br>
**Prima di farci affidamento:** [Limiti noti](#limiti-noti) · [Cosa è stato provato](#cosa-è-stato-provato) · [Versioni](#versioni)<br>
**Il progetto:** [Documentazione](#documentazione) · [Sviluppo](#sviluppo) · [Licenza](#licenza)

## App o estensione?

| | App | Estensione |
|---|---|---|
| **Ideale per** | Film, concerti e musica fuori dal browser | I siti di streaming |
| **Agisce su** | Ogni programma, e scegli quali includere o escludere | Siti e schede, ciascuno con la sua regola e il suo suono |
| **Funziona con** | Windows 10 (2004) o successivo, Linux con PipeWire, macOS 14.2 o successivo | Chrome, Edge, Brave, Opera, Vivaldi, Firefox |
| **5.1 originale da un sito** | Solo se il browser lo manda | Sì, dove il sito lo permette |
| **Ritardo aggiunto** | Circa 50 ms su un computer di prova Windows, [dettagli](docs/desktop.it.md#ritardo) | Al massimo circa 11 ms di elaborazione |

Puoi tenerle entrambe. In quel caso escludi il browser dall'app, nella scheda **Programmi**, altrimenti quel suono viene elaborato due volte.

## Installazione

### L'app

| Sistema | File nell'[ultima release](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest) | Da sapere |
|---|---|---|
| Windows | `…_x64-setup.exe` | Non è firmata: scegli **Ulteriori informazioni**, poi **Esegui comunque** |
| macOS | `…_universal.dmg` | Non è autenticata da Apple: consentila in **Privacy e sicurezza** |
| Debian, Ubuntu, Mint | `…_amd64.deb` | PipeWire 0.3.65 o successivo |
| Fedora, openSUSE | `….x86_64.rpm` | PipeWire 0.3.65 o successivo |
| Altri sistemi Linux | `…_amd64.AppImage` | Prima rendilo eseguibile |

**[L'app, passo per passo](docs/desktop.it.md#installazione)**

### L'estensione

| Browser | File | Resta installata? |
|---|---|---|
| Chrome, Edge, Brave, Opera, Vivaldi | `…-chrome.zip` | Sì |
| Firefox | `…-firefox.xpi` | **No.** Mozilla non l'ha ancora firmata, quindi Firefox la rimuove alla chiusura |
| Firefox Developer Edition, Nightly, ESR | `…-firefox.xpi` | Sì, dopo aver [cambiato un'impostazione](docs/install.it.md#firefox-developer-edition-nightly-esr) |
| Safari | | Non supportato, [ecco perché](docs/install.it.md#safari) |

**[L'estensione, passo per passo](docs/install.it.md)**

### Il primo minuto

1. Fai suonare qualcosa e premi **Attiva**.
2. Scegli la **Periferica di uscita** con la tabella qui sotto.
3. Guarda gli indicatori: **Sorgente** è ciò che arriva, **Uscita** è ciò che ricevono le casse.
4. Premi **A/B** per confrontare con l'originale a pari volume.

## Scegli la periferica

| Hai | Scegli | Ottieni |
|---|---|---|
| Casse stereo | Casse stereo | Downmix regolabile |
| Cuffie normali | Cuffie (7.1.4 virtuale) | 7.1.4 calcolato per due orecchie |
| Cuffie o driver che creano già il 7.1 | Cuffie con 7.1 proprio | 7.1 o stereo puro, per non raddoppiare l'effetto |
| Un impianto qualsiasi, da 2.1 a 7.1 | Il profilo casse corrispondente | Un segnale per cassa |
| Una soundbar | Soundbar (5.1 / 7.1) | 5.1 o 7.1; l'altezza la aggiunge la barra, se sa farlo |
| Una periferica che accetta 10 o 12 canali PCM | 5.1.4 o 7.1.4 con canali in altezza | Canali in altezza veri |

Se la periferica accetta meno canali del profilo, il pannello lo dice e l'uscita si adegua.

<p><img src="docs/img/layouts.it.svg" alt="Otto stanze viste dall'alto, dal 2.0 al 7.1.4, con la posizione e il nome di ogni cassa"></p>

## Imposta il numero di canali

Browser e programmi possono mandare solo i canali che il sistema offre.

<details>
<summary><b>Windows</b></summary>

1. Premi `Win+R`, scrivi `mmsys.cpl` e premi Invio.
2. In **Riproduzione** scegli la periferica, impostala come predefinita e premi **Configura**.
3. Scegli 7.1 se c'è, altrimenti 5.1. Se **Configura** è grigio o c'è solo Stereo, Windows può mandare solo lo stereo a quella periferica.
4. Riavvia il browser.

In cuffia usa una sola virtualizzazione: spegni Windows Sonic, Dolby Atmos o DTS quando usi la nostra.

</details>

<details>
<summary><b>Linux</b></summary>

Firefox segue la periferica, quindi basta scegliere il suo profilo surround nelle impostazioni audio. Chrome legge invece il numero di canali **predefinito** del server audio, e richiede la modifica qui sotto.

PipeWire, in `~/.config/pipewire/pipewire-pulse.conf.d/surround.conf`:

```
pulse.properties = {
    pulse.default.position = [ FL FR FC LFE RL RR ]
}
```

Poi esegui `systemctl --user restart pipewire-pulse` e riavvia il browser.

PulseAudio, in `~/.config/pulse/daemon.conf`:

```
default-sample-channels = 6
default-channel-map = front-left,front-right,front-center,lfe,rear-left,rear-right
```

Poi esegui `pulseaudio -k` e riavvia il browser.

</details>

<details>
<summary><b>macOS</b></summary>

Apri **Configurazione MIDI Audio**, scegli la periferica e usa **Configura altoparlanti**.

</details>

## Funzioni

**Il suono**

- **Upmix che ascolta.** Riempie ciò che le tue casse hanno e la sorgente no: da stereo a 5.1, da 5.1 a 7.1 o 7.1.4. Ogni frequenza è collocata in base a livello e fase: le voci restano davanti, l'ambiente va ai lati, dietro e in alto.
- **Downmix sotto il tuo controllo.** I canali vengono allineati prima di sommarli, così nulla si cancella. Anteriori, centrale, posteriori e subwoofer hanno ciascuno il proprio livello. Dialoghi bassi? Alza il centrale.
- **7.1.4 virtuale con qualsiasi cuffia.** Dodici casse attorno e sopra di te, calcolate con misure d'orecchio del MIT Media Lab. Nessun software del produttore.
- **Volume costante.** Pubblicità e nuovi video non ti fanno più saltare, e le scene sussurrate restano sussurrate.

**Il controllo**

- **Profili** per cuffie, soundbar e casse: stereo, 2.1, 3.0, 3.1, 4.0, 4.1, 5.0, 5.1, 7.1, 5.1.4 e 7.1.4.
- **Preset.** Cinque già pronti, più i tuoi. Nell'estensione ogni sito può avere il suo suono.
- **Regole.** Sempre attivo o sempre spento: per un programma nell'app, per un sito o una scheda nell'estensione.
- **Calibrazione.** Livello e ritardo per ogni cassa, regolati a orecchio.
- **Matrix.** Una griglia libera per qualsiasi instradamento ti venga in mente.

**Vedere e confrontare**

- **VU meter** su ogni canale, per sorgente e uscita, anche in una finestra a parte.
- **Confronto A/B onesto.** `Alt+Shift+B` passa all'originale a pari volume.
- **Prova canali.** Un canale alla volta, per sentire dove finisce.
- **22 lingue,** con arabo e persiano da destra a sinistra.

<p><img src="docs/guide/it/vu-meter.png" alt="Finestra dei VU meter con due canali in ingresso e otto in uscita"></p>

## Come funziona

<p><img src="docs/img/chain.it.svg" alt="Il suono passa per sorgente, mix, ampiezza stereo, subwoofer, ritardo posteriori, volume costante, volume, stanza virtuale, calibrazione e limiter"></p>

Sweet Spot ascolta prima quali canali portano davvero suono, perché molti programmi mandano un flusso 5.1 anche per la musica stereo. Poi va dritto da quella disposizione alla tua, senza mai passare dallo stereo. Se le due coincidono già, i canali non vengono rimescolati affatto.

La [guida](docs/guide.it.md) spiega ogni comando lungo il percorso: cosa fa, intervallo, valore iniziale e quando cambiarlo.

## Avvio automatico

Finché non decidi altro, l'estensione parte solo quando la attivi. Nella scheda **Automatico** puoi tenere un sito o una scheda sempre attivi o sempre spenti, attivarla ovunque tranne poche eccezioni, e dare a ogni sito il suo preset. I dettagli sono nella [guida](docs/guide.it.md#automatico), che spiega anche [quali permessi](docs/guide.it.md#permessi-per-lavvio-automatico) servono.

L'app ha invece la scheda **Programmi**, e può [partire con il computer](docs/desktop.it.md#come-si-usa).

## Se arrivi da foobar2000

Il pannello segue i componenti di foobar2000 per i canali, quindi i nomi dovrebbero suonarti familiari.

| foobar2000 | Sweet Spot |
|---|---|
| Channel Mixer: upmix, downmix, subwoofer, ritardo posteriori, ampiezza stereo | Schede Principale, Upmix, Downmix e Subwoofer |
| FreeSurround: immagine centrale, spostamento, profondità, avvolgimento, focalizzazione, separazione | Scheda Campo sonoro |
| Matrix Mixer: instradamento libero, normalizzazione facoltativa | Scheda Matrix |

Tutto il codice è originale. FreeSurround è software GPL: sono stati usati come riferimento solo i nomi e gli intervalli documentati dei parametri. Il progetto non è affiliato a foobar2000.

## Privacy

Il suono viene elaborato sul tuo computer e non viene mai registrato né inviato. Non ci sono account, telemetria o controllo degli aggiornamenti: dopo l'installazione nulla qui contatta un server. Le impostazioni restano nel browser o in [un file sul tuo computer](docs/desktop.it.md#le-tue-impostazioni). A cosa serve ogni permesso del browser è spiegato [qui](docs/install.it.md#cosa-chiede-lestensione).

## Limiti noti

Questi riguardano l'estensione. L'app ha [il suo elenco](docs/desktop.it.md#limiti-noti).

- **Se il sito manda stereo, la sorgente è stereo.** YouTube non elenca i browser tra i dispositivi con 5.1. L'upmix simula lo spazio, non recupera un mix mai arrivato.
- **Accesso diretto** conserva i canali originali. Non funziona se il sito serve l'audio da un altro dominio senza permesso (CORS).
- **Firefox si ferma a 8 canali.** Accetta periferiche da 10 ma non ci suona nulla, quindi 5.1.4 e 7.1.4 diventano 7.1. Il 7.1.4 virtuale in cuffia funziona.
- **Cattura scheda** è la riserva solo di Chrome. Chrome fornisce al massimo lo stereo, quindi va bene per l'upmix, non per un vero downmix. Può disturbare lo schermo intero.
- **Ritardo.** L'upmix con campo sonoro e il downmix adattivo aggiungono circa 11 ms, mai entrambi. Gli altri modi non ne aggiungono.
- **Dopo aver disattivato** l'accesso diretto, ricarica la pagina per riavere il downmix del browser.

## Cosa è stato provato

Questa tabella riguarda l'estensione. L'app ha [la sua](docs/desktop.it.md#cosa-è-stato-provato).

| | Stato |
|---|---|
| Chromium su Linux, segnali di test, uscite virtuali da stereo a 7.1.4 | ✅ Provato |
| Motore di Firefox (Floorp 12.21, Gecko 162) su Linux, stessi segnali, uscite da 2.1 a 7.1 | ✅ Provato |
| Firefox 161 originale di Mozilla su Linux: una pagina vera, in stereo e in cuffia | ✅ Provato |
| PulseAudio | ✅ Provato |
| Upmix da stereo a 5.1 e prova canali su una soundbar vera | 👤 Funzionanti secondo un utente (0.4.0) |
| Edge, Brave, Opera, Vivaldi | ➖ Stesso pacchetto di Chrome, non provati uno per uno |
| Impostazioni di PipeWire per Chrome | ➖ Ricavate dal codice sorgente, non eseguite |
| Windows e macOS, da noi | ❌ Non ancora |
| Netflix e altri servizi protetti | ❌ Non ancora |
| Altre cuffie, casse e soundbar vere | ❌ Non ancora |
| Contenuti 5.1 veri su una periferica vera | ❌ Non ancora. Nell'[app](docs/desktop.it.md#cosa-è-stato-provato) funzionano, secondo un utente |
| Traduzioni | ❌ Non riviste da madrelingua |

## Versioni

Nella [pagina delle release](https://github.com/KonjikiNoYami1991/SweetSpot/releases) trovi tutti i pacchetti. Novità della 0.6.3 rispetto alla v0.6.0:

- App ed estensione hanno ora lo stesso numero di versione, 0.6.3, scritto nella finestra sotto il nome.
- L'upmix con campo sonoro e il downmix adattivo aggiungono circa 11 ms. Nella v0.6.0 ne aggiungono 43.
- L'app è più rapida nel complesso, e mostra il suo ritardo nel pannello.
- Nei film l'app fa [partire prima l'audio](docs/desktop.it.md#labbra-a-tempo) a Jellyfin, mpv, VLC, MPC-HC, MPC-BE e altri lettori, così labbra e voci coincidono.
- **Ritardo audio**, da 0 a 300 ms, nell'app e nell'estensione.
- Un **?** accanto a ogni comando tecnico lo spiega, in tutte le 22 lingue.
- Su Windows l'app gestisce [passthrough e modalità esclusiva](docs/desktop.it.md#passthrough-e-modalità-esclusiva), e scegli tu come.

## Documentazione

| Pagina | Cosa trovi |
|---|---|
| [Installare l'estensione](docs/install.it.md) | Ogni browser passo per passo, aggiornamenti, permessi, problemi |
| [L'app per computer](docs/desktop.it.md) | Installazione, programmi, periferiche, ritardo, passthrough |
| [Guida a ogni comando](docs/guide.it.md) | Ogni scheda e cursore, configurazioni per le tue casse, ricette, glossario |

Manca qualcosa o c'è un errore? [Apri una segnalazione](https://github.com/KonjikiNoYami1991/SweetSpot/issues) e scrivi sistema, browser o programma, periferica di uscita e la riga che leggi sotto gli indicatori.

## Sviluppo

Questi passi sono per l'estensione, che non ha dipendenze. In Chrome carica la cartella così com'è; per Firefox esegui la creazione del pacchetto, che scrive il suo manifest. Per compilare l'app vedi [la sua pagina](docs/desktop.it.md#compilarla).

```sh
node --test test/*.test.js       # prove di motore audio, regole e guida
python3 test/firefox.py          # l'estensione impacchettata in Firefox, registrata (Linux)
python3 tools/build-locales.py   # rigenera _locales/ da tools/lang/
python3 tools/build-zip.py       # crea lo zip per Chrome e l'xpi per Firefox in dist/
python3 tools/build-art.py       # ridisegna le illustrazioni in docs/img/
```

| Percorso | Cosa fa |
|---|---|
| `lib/worklet.js` | Mixer, campo sonoro, limiter e VU meter, nel thread audio |
| `lib/engine.js` | Grafo audio, instradamento, resa in cuffia |
| `lib/hrir.js` | Come una testa sente ogni cassa virtuale |
| `lib/defaults.js` | Impostazioni, intervalli, preset, profili |
| `lib/rules.js`, `auto.js` | Avvio automatico: quale scelta vince e il controllo su ogni pagina |
| `content.js` | Accesso diretto all'audio della pagina |
| `background.js`, `offscreen.js` | Avvio, arresto e cattura scheda (Chrome) |
| `ui/` | Pannello, finestra VU meter, prova canali |
| `lib/sound.js` | Preset personali, preset per sito e calibrazione: cosa vale dove |
| `docs/guide.md`, `docs/guide.it.md` | La guida. Una prova la confronta con i comandi reali |
| `desktop/` | L'[app per computer](docs/desktop.it.md) |
| `tools/lang/` | Traduzioni, una stringa per riga |

## Licenza

Copyright (C) 2026 SweetSpot contributors.

Sweet Spot è software libero: puoi ridistribuirlo e modificarlo secondo i termini della [GNU General Public License, versione 3](LICENSE) (testo ufficiale in inglese). È fornito senza alcuna garanzia. Le casse virtuali usano le [risposte della testa KEMAR](https://sound.media.mit.edu/resources/KEMAR.html) misurate da Bill Gardner e Keith Martin, MIT Media Lab, 1994, fornite senza restrizioni d'uso. L'estensione non include altro materiale di terzi; le librerie dell'app sono elencate in `desktop/Cargo.lock`.
