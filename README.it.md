<div align="center">

<img src="icons/128.png" width="96" alt="Icona di Sweet Spot">

# Sweet Spot

**Ogni sorgente su ogni impianto, dal mono al 7.1.4, nel browser e in ogni programma.**

Downmix regolabile, upmix vero, 7.1.4 virtuale in cuffia e un VU meter per ogni canale.

**[Scarica](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest)** · **[Installa l'estensione](docs/install.it.md)** · **[App per computer](docs/desktop.it.md)** · **[Guida a ogni comando](docs/guide.it.md)**

[English](README.md) · **Italiano**

</div>

<table>
<tr>
<td width="50%"><img src="docs/panel-upmix.png" alt="Pannello con upmix da stereo a 7.1 e controlli del campo sonoro"></td>
<td width="50%"><img src="docs/panel-downmix.png" alt="Pannello con downmix da 5.1 a stereo e un livello per ogni gruppo di canali"></td>
</tr>
<tr>
<td align="center">Sorgente stereo, uscita 7.1</td>
<td align="center">Sorgente 5.1, uscita stereo</td>
</tr>
</table>

> [!NOTE]
> La versione 0.6.1 è un prototipo. Prima di farci affidamento guarda [cosa è stato provato](#cosa-è-stato-provato).

> [!TIP]
> **Novità: Sweet Spot è anche un'app per Linux, Windows e macOS.** Agisce su tutto l'audio del computer e scegli tu quali programmi includere o escludere. [Scopri l'app](docs/desktop.it.md). Questa pagina parla dell'estensione per browser.

## Indice

- [Funzioni](#funzioni)
- [Installazione](#installazione)
- [Scegli la periferica](#scegli-la-periferica)
- [Imposta il numero di canali](#imposta-il-numero-di-canali)
- [Avvio automatico ed esclusioni](#avvio-automatico-ed-esclusioni)
- [Controlli](#controlli)
- [Limiti noti](#limiti-noti)
- [Cosa è stato provato](#cosa-è-stato-provato)
- [Sviluppo](#sviluppo)
- [Licenza](#licenza)

## Funzioni

- **Downmix sotto il tuo controllo.** I canali vengono allineati prima di sommarli, così nulla si cancella. Regoli anteriori, centrale, posteriori e subwoofer quando il 5.1 o il 7.1 diventa stereo. Se i dialoghi sono bassi, alza il centrale.
- **Upmix che ascolta.** Riempie ciò che le tue casse hanno e la sorgente no: da stereo a 5.1, da 5.1 a 7.1 o 7.1.4, 3.0, 4.0. Ogni frequenza è collocata in base a livello e fase: le voci restano davanti, l'ambiente va ai lati, dietro e in alto.
- **7.1.4 virtuale con qualsiasi cuffia.** Dodici casse attorno e sopra di te, calcolate con misure d'orecchio del MIT Media Lab. Nessun software del produttore.
- **Profili per ogni periferica.** Cuffie, soundbar, stereo, 2.1, 3.0, 3.1, 4.0, 4.1, 5.0, 5.1, 7.1, 5.1.4 e 7.1.4.
- **I tuoi preset.** Salvali con un nome e dai a ogni sito il suo suono.
- **Confronto A/B onesto.** Passi all'originale a pari volume con `Alt+Shift+B`.
- **Volume costante.** Pubblicità e nuovi video non ti fanno più saltare, e le scene sussurrate restano sussurrate.
- **Calibrazione delle casse.** Livello e ritardo per ogni cassa, regolati a orecchio.
- **Parte dove vuoi tu.** Tieni un sito o una scheda sempre attivi o sempre spenti.
- **VU meter.** Uno per canale, per sorgente e uscita, anche in una finestra a parte.
- **Prova canali.** Suona un canale alla volta e senti dove finisce.
- **22 lingue,** con arabo e persiano da destra a sinistra.

![Finestra dei VU meter con due canali in ingresso e otto in uscita](docs/vu-meter.png)

## Installazione

| Browser | Come |
|---|---|
| Chrome, Edge, Brave, Opera, Vivaldi | Un solo zip per tutti, caricato come estensione non pacchettizzata. Resta installata |
| Firefox | Solo caricamento temporaneo: **Firefox la rimuove alla chiusura**, perché il pacchetto non è ancora firmato da Mozilla |
| Firefox Developer Edition, Nightly, ESR | Installazione permanente dopo aver messo `xpinstall.signatures.required` su `false` in `about:config` ([come](docs/install.it.md#firefox-developer-edition-nightly-esr)) |
| Safari | Non supportato, [ecco perché](docs/install.it.md#safari) |

**[Istruzioni passo per passo per ogni browser](docs/install.it.md)**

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

## Imposta il numero di canali

Il browser può mandare solo i canali che il sistema gli offre.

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

## Avvio automatico ed esclusioni

Apri la scheda **Automatico** del pannello. Finché non cambi nulla lì, Sweet Spot parte solo quando lo attivi tu.

| Scelta | Cosa fa |
|---|---|
| Questo sito | Sempre attivo o sempre spento qui, sottodomini compresi. `music.youtube.com` può differire da `youtube.com` |
| Questa scheda | Sempre attivo o sempre spento in questa scheda, qualunque sito mostri |
| Altri siti | Cosa succede ovunque altrove. Scegli **Sempre attivo** e segna le eccezioni come **Sempre spento** |
| Siti salvati | L'elenco completo. Aggiungi, cambia o rimuovi un sito senza visitarlo |

- **Ordine.** Questa scheda, poi il pulsante principale sul sito attuale, poi i siti salvati, poi gli altri siti. Premere il pulsante principale annulla la scelta per la scheda.
- **Quanto dura la scelta di una scheda.** Finché non la chiudi. Firefox la conserva anche quando ripristina la sessione dopo un riavvio. Chrome la dimentica alla chiusura del browser: per qualcosa di permanente salva il sito.
- **Permesso.** Per partire senza un clic serve l'accesso al sito. Il browser lo chiede per i siti che segni, o per tutti se scegli **Sempre attivo** per una scheda o per gli altri siti. Per **Sempre spento** non serve.
- **I player incorporati** da un altro dominio richiedono l'accesso a tutti i siti.
- **Solo accesso diretto.** La cattura scheda richiede un clic, quindi non parte mai da sola.

Ogni sito può avere anche il suo preset. Esporta e Importa comprendono siti, preset e calibrazione.

## Controlli

La [guida](docs/guide.it.md) spiega ogni comando: cosa fa, intervallo, valore iniziale e quando cambiarlo.

Il pannello segue i componenti di foobar2000 per i canali, quindi i nomi dovrebbero suonarti familiari.

| foobar2000 | Sweet Spot |
|---|---|
| Channel Mixer: upmix, downmix, subwoofer, ritardo posteriori, ampiezza stereo | Schede Principale, Upmix, Downmix e Subwoofer |
| FreeSurround: immagine centrale, spostamento, profondità, avvolgimento, focalizzazione, separazione | Scheda Campo sonoro |
| Matrix Mixer: instradamento libero, normalizzazione facoltativa | Scheda Matrix |

Tutto il codice è originale. FreeSurround è software GPL: sono stati usati come riferimento solo i nomi e gli intervalli documentati dei parametri. Il progetto non è affiliato a foobar2000.

**Leggere i VU meter.** La barra è il livello medio con i tempi di un VU meter (300 ms). La linea è il picco, trattenuto per 1,5 secondi. La scala va da -60 a 0 dBFS. L'uscita è misurata prima del limiter e, in cuffia, sulle casse virtuali.

## Limiti noti

- **Se il sito manda stereo, la sorgente è stereo.** YouTube non elenca i browser tra i dispositivi con 5.1. L'upmix simula lo spazio, non recupera un mix mai arrivato.
- **Accesso diretto** conserva i canali originali. Non funziona se il sito serve l'audio da un altro dominio senza permesso (CORS).
- **Firefox si ferma a 8 canali.** Accetta periferiche da 10 ma non ci suona nulla, quindi 5.1.4 e 7.1.4 diventano 7.1. Il 7.1.4 virtuale in cuffia funziona.
- **Cattura scheda** è la riserva solo di Chrome. Chrome fornisce al massimo lo stereo, quindi va bene per l'upmix, non per un vero downmix. Può disturbare lo schermo intero.
- **Ritardo.** L'upmix con campo sonoro e il downmix adattivo aggiungono circa 11 ms, mai entrambi. Gli altri modi non ne aggiungono.
- **Dopo aver disattivato** l'accesso diretto, ricarica la pagina per riavere il downmix del browser.

## Cosa è stato provato

| | Stato |
|---|---|
| Chromium su Linux, segnali di test, uscite virtuali da stereo a 7.1.4 | Provato |
| Motore di Firefox (Floorp 12.21, Gecko 162) su Linux, stessi segnali, uscite da 2.1 a 7.1 | Provato |
| Firefox 161 originale di Mozilla su Linux: una pagina vera, in stereo e in cuffia | Provato |
| PulseAudio | Provato |
| Impostazioni di PipeWire | Ricavate dal codice sorgente, non eseguite |
| Windows, macOS | Non ancora provati |
| Netflix e altri servizi protetti | Non ancora provati |
| Upmix da stereo a 5.1 e prova canali su una soundbar vera | Funzionanti secondo un utente (0.4.0) |
| Edge, Brave, Opera, Vivaldi | Stesso pacchetto di Chrome, non provati uno per uno |
| Altre cuffie, casse e soundbar vere | Non ancora provate |
| Contenuti 5.1 veri su una periferica vera | Funzionano nell'[app per computer](docs/desktop.it.md#cosa-è-stato-provato). Non ancora provati con l'estensione |
| Traduzioni | Non riviste da madrelingua |

## Sviluppo

Nessuna dipendenza. In Chrome carica la cartella così com'è; per Firefox esegui la creazione del pacchetto, che scrive il suo manifest.

```sh
node --test test/*.test.js       # prove di motore audio, regole e guida
python3 test/firefox.py          # l'estensione impacchettata in Firefox, registrata (Linux)
python3 tools/build-locales.py   # rigenera _locales/ da tools/lang/
python3 tools/build-zip.py       # crea lo zip per Chrome e l'xpi per Firefox in dist/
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
