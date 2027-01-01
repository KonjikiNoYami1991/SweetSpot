<div align="center">

<p><img src="../icons/128.png" width="72" alt="Icona di Sweet Spot"></p>

# Sweet Spot per il computer

[English](desktop.md) · **Italiano** · [← README](../README.it.md)

</div>

Lo stesso motore audio dell'estensione, per tutto ciò che il computer suona: lettori, giochi, chiamate, browser. Scegli tu quali programmi ci passano.

<p align="center"><img src="desktop-main.it.png" width="420" alt="La finestra dell'app con indicatori, profilo, preset e periferica"> <img src="desktop-programs.it.png" width="420" alt="La scheda Programmi: ogni programma segue la regola generale, oppure è sempre attivo o sempre spento"></p>

> [!NOTE]
> Questa pagina descrive l'app 0.6.3. È giovane e provata soprattutto con periferiche simulate: guarda [cosa è stato provato](#cosa-è-stato-provato). L'app della release v0.6.0, che si chiamava 0.1.0, ha un ritardo maggiore, non lo mostra e non ha la scelta **Passthrough**, **Ritardo audio** e **Labbra a tempo**.

**Indice:** [App o estensione?](#app-o-estensione) · [Installazione](#installazione) · [Come si usa](#come-si-usa) · [Ritardo](#ritardo) · [Labbra a tempo](#labbra-a-tempo) · [Passthrough e modalità esclusiva](#passthrough-e-modalità-esclusiva) · [Messaggi](#messaggi) · [Risolvi un problema](#risolvi-un-problema) · [Le tue impostazioni](#le-tue-impostazioni) · [Limiti noti](#limiti-noti) · [Cosa è stato provato](#cosa-è-stato-provato) · [Compilarla](#compilarla)

## App o estensione?

| | App | Estensione |
|---|---|---|
| Agisce su | Ogni programma | I siti, una scheda alla volta |
| Scegli | Programmi | Siti e schede |
| Canali | Fino a 12 (7.1.4) su Linux e macOS, quanti ne offre la periferica su Windows | Fino a 12 in Chromium, 8 in Firefox |
| 5.1 vero dai siti di streaming | Solo se il browser lo manda | Sì, dove il sito lo permette |
| Serve | Un'installazione | Solo il browser |

Puoi tenerle entrambe. **Nella scheda Programmi dell'app metti il browser su Sempre spento se lì lavora l'estensione**, altrimenti il suo audio viene elaborato due volte.

## Installazione

Scarica il pacchetto per il tuo sistema dalla [pagina delle release](https://github.com/KonjikiNoYami1991/SweetSpot/releases).

### Linux

Serve PipeWire 0.3.65 o successivo con WirePlumber, lo standard delle distribuzioni desktop attuali. I sistemi che usano ancora PulseAudio non sono supportati.

| Pacchetto | Per |
|---|---|
| `.deb` | Debian 12, Ubuntu 24.04 e successive, Mint 22 |
| `.rpm` | Fedora, openSUSE |
| `.AppImage` | Tutte le altre. Rendilo eseguibile e aprilo |

Da terminale, nella cartella del file scaricato:

```sh
sudo apt install ./Sweet.Spot_*_amd64.deb        # Debian, Ubuntu, Mint
sudo dnf install ./Sweet.Spot-*.x86_64.rpm       # Fedora
chmod +x Sweet.Spot_*_amd64.AppImage && ./Sweet.Spot_*_amd64.AppImage
```

Premi **Attiva**. Compare una periferica chiamata *Sweet Spot*, che diventa l'uscita del sistema. Quando spegni o chiudi l'app torna l'uscita di prima.

### Windows

Serve Windows 10 versione 2004 o successiva. Non servono driver né cavi virtuali.

1. Apri il programma di installazione. **Non è firmato**, quindi Windows mostra *PC protetto da Windows*: scegli **Ulteriori informazioni**, poi **Esegui comunque**.
2. Scegli se installarla **per chiunque usi questo computer** o **solo per te**. Con un account amministratore Windows chiede prima il permesso; senza, l'app si installa solo per te. In ogni caso ciascun utente ha le sue impostazioni. Se era già installata nell'altro modo, il programma di installazione la sposta: resta una copia sola, con le tue impostazioni.
3. Per il surround apri `mmsys.cpl`, seleziona le tue casse, premi **Configura** e scegli 5.1 o 7.1. I programmi mandano solo i canali impostati lì.
4. Premi **Attiva**.

<details>
<summary><b>Installazione silenziosa, e rimozione da un computer condiviso</b></summary>

`/S` installa in silenzio, con `/AllUsers` o `/CurrentUser` per scegliere. Prima di rimuovere un'app installata per tutti, chiudila anche nelle sessioni degli altri utenti.

</details>

**Cosa succede ai programmi.** Con l'app attiva ogni programma suona 80 dB più piano, troppo piano per sentirlo, e l'app ne riproduce l'audio a livello pieno. Quando la spegni, la chiudi o si interrompe all'improvviso, i programmi riprendono il loro volume. Se spegni il computer con l'app attiva, all'accesso successivo Windows la avvia una volta per fare lo stesso. Se un programma dovesse restare muto, apri Sweet Spot.

**Film in 5.1 con cuffie stereo.** I programmi vedono una periferica stereo e mandano stereo. Per avere tutti i canali devono suonare su un'uscita surround: una vera che non usi, per esempio una HDMI libera, o un cavo virtuale come [VB-CABLE](https://vb-audio.com/Cable/). Impostala su 5.1 o 7.1 in `mmsys.cpl` e sceglila in **Preleva da**. È facoltativo.

### macOS

Serve macOS 14.2 o successivo. Non servono driver.

1. Apri il `.dmg` e trascina Sweet Spot in Applicazioni.
2. **L'app non è autenticata da Apple**, quindi la prima volta macOS la blocca. Apri **Impostazioni di Sistema > Privacy e sicurezza** e premi **Apri comunque**.
3. Premi **Attiva** e consenti la registrazione dell'audio di sistema. Sweet Spot usa il suono solo per elaborarlo e riprodurlo: non salva e non invia nulla.

Se hai rifiutato per errore, consentilo in **Impostazioni di Sistema > Privacy e sicurezza > Registrazione schermo e audio di sistema**.

Con un'uscita stereo i programmi mandano già stereo. Per ricevere 5.1 o 7.1 veri installa [BlackHole](https://github.com/ExistentialAudio/BlackHole), rendilo l'uscita del sistema e scegli cuffie o casse in **Riproduci su**.

## Come si usa

Il pannello è quello dell'estensione, quindi vale la [guida a tutti i comandi](guide.it.md). Queste parti sono diverse. Le prime quattro sono in fondo alla scheda **Principale**. Il **?** accanto a un nome lo spiega.

| Comando | Cosa fa |
|---|---|
| **Riproduci su** | La periferica che suona il risultato. *Come il sistema* segue quella che avevi |
| **Preleva da** (Windows, macOS) | L'uscita su cui suonano i programmi. *Automatico* va bene quasi sempre: su Windows preleva ogni programma da solo |
| **Passthrough** (Windows) | Cosa fare quando un lettore vuole la periferica tutta per sé, vedi [sotto](#passthrough-e-modalità-esclusiva) |
| **Avvia con il computer** | Apre l'app nascosta, con l'audio come l'avevi lasciato |
| **Programmi > Altri programmi** | Cosa succede ai programmi senza una scelta propria |
| **Programmi > l'elenco** | *Sempre attivo* o *Sempre spento* per un programma. Ha effetto mentre suona |
| **Programmi > Labbra a tempo** | Permette ai lettori video di anticipare l'audio, vedi [sotto](#labbra-a-tempo) |

- **Per elaborare un solo programma** metti *Altri programmi* su Sempre spento e quel programma su *Sempre attivo*.
- **Se su Windows hai scelto un'uscita in Preleva da,** alcuni programmi seguono la tua scelta solo quando ripartono.
- **Un programma che non c'è nell'elenco** compare dopo aver suonato qualcosa. Una ♪ segna quelli che stanno suonando.
- **Ogni periferica ricorda il suo profilo.** Colleghi le cuffie e torna il loro. Una periferica mai vista parte dal suo numero di canali: con due *Casse stereo*, con sei *Casse 5.1*.
- **Chiudere la finestra** lascia l'audio attivo. Per fermarlo usa **Esci** nell'icona vicino all'orologio. Se il tuo desktop Linux non mostra quelle icone, riapri l'app per riavere la finestra.
- **`Alt+Shift+B`** confronta con l'originale da qualsiasi programma, su Windows e macOS.

## Ritardo

Il suono che passa dall'app arriva un po' più tardi. Il pannello mostra di quanto, dal vivo, tra **Sorgente** e **Uscita** (*Ritardo NN ms*). È una stima, precisa entro circa 10 ms.

| Su un computer di prova Windows con una periferica virtuale | v0.6.0 | Ora |
|---|---|---|
| Niente da mixare | 98 ms | da 42 a 51 ms |
| Upmix con campo sonoro | 131 ms | da 48 a 62 ms |
| Un programma escluso | | **0 ms** |

La maggior parte è Windows che consegna e riprende il suono, e non si può togliere. Le uscite che lavorano solo a passi di 10 ms ne chiedono di più: da 72 a 84 ms sullo stesso computer. Linux e macOS non sono stati misurati così.

**Giochi e chiamate.** Escludili nella scheda **Programmi**: non hanno nessun ritardo aggiunto.

**Film e concerti.** L'app lo recupera con l'aiuto del lettore, vedi [Labbra a tempo](#labbra-a-tempo).

**Più tardi, apposta.** Se senti le parole prima che si muovano le labbra, alza **Ritardo audio** nella scheda **Principale**, da 0 a 300 ms. I lettori non lo compensano.

**Qualche millisecondo in meno.** L'upmix **Surround** e il downmix **Standard** evitano gli 11 ms dei modi più raffinati.

## Labbra a tempo

L'app non può suonare qualcosa prima che arrivi, ma un lettore video ha tutto il file e può mandare l'audio in anticipo. Sweet Spot gli dice di quanto, e lo aggiorna se il ritardo cambia. Succede solo mentre c'è un video. La musica e i programmi che hai escluso non vengono toccati.

**Su Linux** non c'è niente da impostare: Sweet Spot dichiara il suo ritardo al sistema, e i lettori che tengono insieme audio e immagini lo leggono lì.

**Su Windows e macOS** apri la scheda **Programmi**, cerca **Labbra a tempo** e premi **Collega** accanto al tuo lettore. Il pulsante compare per i lettori trovati nel computer. **Scollega** rimette tutto com'era.

| Lettore | Come | Provato |
|---|---|---|
| App desktop di Jellyfin | **Collega**, a Jellyfin chiuso | ✅ 2.1.0-pre2 e Jellyfin Media Player 1.12.0 su Windows. Su macOS non provata |
| mpv, mpv.net | **Collega**, poi riapri il lettore | ✅ mpv su Windows. mpv.net, e mpv su macOS: non provati |
| VLC | **Collega**, a VLC chiuso | ✅ Windows. macOS: non provato |
| MPC-HC, il lettore dei pacchetti K-Lite | **Collega** | ✅ Windows |
| MPC-BE | **Collega** | ✅ Windows |
| SMPlayer, con mpv al suo interno | **Collega** | ✅ Windows |
| Lettori su Linux | Da soli | ✅ Il ritardo arriva al sistema. mpv e gli altri non verificati uno per uno |
| IINA (macOS) | A mano: `audio-delay` tra le opzioni aggiuntive di mpv, nelle sue impostazioni avanzate | ❌ Non provato |
| Kodi | A mano: [*Audio offset*](https://kodi.wiki/view/Audio_and_Subtitle_Settings) durante un film, poi *Set as default for all videos*. Qui è al contrario: scegli *Ahead by*, un valore positivo | ❌ Non provato |
| Plex HTPC, PotPlayer e altri con un'impostazione del ritardo audio | A mano, con un valore negativo | ❌ Non provati |
| Browser, *Lettore multimediale* di Windows, app di streaming | Non conosciamo un modo per anticipare l'audio | |

"Provato" significa il lettore vero sulle macchine Windows di GitHub, con una periferica audio simulata: il lettore fa davvero partire l'audio prima, del ritardo che Sweet Spot dichiara. Su un PC vero, un utente riferisce un ritardo quasi trascurabile con Jellyfin. Gli altri non sono ancora stati giudicati a occhio e orecchio.

**Regolazione fine**, nello stesso punto, è per il tuo orecchio: se labbra e voci non coincidono ancora, spostala a passi di 5 ms, da -100 a +100. I valori positivi anticipano l'audio. Parte da 0.

**A mano.** Usa il numero che leggi nel pannello, come valore negativo. Per i lettori basati su mpv, **Per il lettore video** nello stesso punto ti dà la riga già pronta da copiare, per esempio `audio-delay=-0.05` per 50 ms. Toglila quando smetti di usare Sweet Spot, e non usarla insieme a **Collega**.

## Passthrough e modalità esclusiva

Riguarda Windows. Con il **passthrough** un lettore manda il suono compresso direttamente alla soundbar o all'amplificatore. Con la **modalità esclusiva** un programma prende la periferica tutta per sé. In entrambi i casi quel suono salta l'app e non si può elaborare. Il passthrough lo fa anche se nel lettore la modalità esclusiva è spenta.

Alla voce **Passthrough** della scheda **Principale** scegli cosa succede:

| Scelta | Cosa succede | Da sapere |
|---|---|---|
| **Lascialo passare intatto** | Sweet Spot lo dice, aspetta e riparte da solo quando la periferica si libera | Decodifica la soundbar, Atmos e DTS:X compresi se ne è capace |
| **Prova a elaborarlo** | Finché Sweet Spot è acceso, Windows rifiuta la modalità esclusiva su quell'uscita, così i lettori ripiegano sui canali normali, se ne sono capaci | mpv e Jellyfin sono fatti per farlo. Altri possono dare errore o restare muti. Si perdono i canali in altezza di Atmos e DTS:X |

L'impostazione di Windows torna com'era quando cambi idea o chiudi l'app.

**Il modo sicuro** è spegnerli entrambi nel lettore e fargli mandare tutti i canali. Nell'[app desktop di Jellyfin](https://github.com/jellyfin/jellyfin-desktop/blob/master/resources/settings/settings_description.json), per esempio:

| Impostazione | Valore |
|---|---|
| Tutti i *Passthrough* | Spenti |
| *Exclusive* | Spento |
| *Device Type* | *Basic* |
| *Channels* | *5.1* o *7.1* |

Per vietarla a tutti i programmi apri `mmsys.cpl`, poi **Proprietà > Avanzate** delle tue casse, e togli la spunta a **Consenti alle applicazioni di assumere il controllo esclusivo del dispositivo**.

## Messaggi

La riga sotto gli indicatori. I messaggi in comune con l'estensione sono nella [guida](guide.it.md#messaggi).

| Messaggio | Cosa fare |
|---|---|
| Attivo: l'audio del computer passa da Sweet Spot. | Niente, va tutto bene |
| Spento: il computer suona come sempre. | Premi **Attiva** |
| Questa periferica accetta …, quindi l'uscita è … | Imposta la periferica su 5.1 o 7.1 nel sistema, o scegli un profilo più piccolo |
| Non arriva alcun suono. In Impostazioni di Sistema, Privacy e sicurezza, consenti a Sweet Spot di registrare l'audio di sistema. | Solo macOS: fallo, vedi [macOS](#macos) |
| Passthrough o modalità esclusiva: il suono di un programma va dritto alla periferica, intatto. … | Niente, oppure [cambia cosa succede](#passthrough-e-modalità-esclusiva) |
| Un programma tiene ancora la periferica tutta per sé. … | Ferma la riproduzione e falla ripartire |
| Nessuna periferica di uscita trovata. | Collegane una, o cercala nelle impostazioni audio del sistema |
| L'audio di sistema non risponde: … | Su Linux controlla che PipeWire e WirePlumber siano in funzione. Altrimenti riapri l'app |
| Impossibile cambiare l'uscita di un programma: … | Chiudi quel programma e riaprilo |

## Risolvi un problema

| Problema | Prova |
|---|---|
| Su Windows un programma è muto dopo che l'app si è chiusa male | Apri Sweet Spot: ridà ai programmi il loro volume |
| **Uscita** resta su 2.0 con un impianto surround | Su Windows, `mmsys.cpl` > le tue casse > **Configura**. Su Linux, il profilo surround della periferica. Su macOS, **Configurazione MIDI Audio** |
| Un film in 5.1 mostra **Sorgente** 2.0 | Il lettore manda stereo. Chiedigli il 5.1 e spegni il passthrough |
| Il browser sembra rimbombare | Lì lavora anche l'estensione: metti il browser su *Sempre spento* in **Programmi** |
| Un film protetto è muto | Metti quel programma su *Sempre spento* |
| Giochi o chiamate sembrano in ritardo | Escludili, vedi [Ritardo](#ritardo) |
| Nei film le voci arrivano dopo le labbra | [Labbra a tempo](#labbra-a-tempo) |
| La finestra non torna | Fai clic sull'icona vicino all'orologio, o riapri l'app |

Altro sul suono vero e proprio nella [guida](guide.it.md#risolvi-un-problema).

## Le tue impostazioni

L'app le tiene in `settings.json`, in questa cartella:

| Sistema | Cartella |
|---|---|
| Windows | `%APPDATA%\io.github.konjikinoyami1991.sweetspot` |
| Linux | `~/.config/io.github.konjikinoyami1991.sweetspot` |
| macOS | `~/Library/Application Support/io.github.konjikinoyami1991.sweetspot` |

- **Copia di sicurezza.** Chiudi l'app e copia il file. Contiene tutto, programmi e periferiche compresi.
- **Tra app ed estensione.** **Esporta** da una e **Importa** nell'altra: passano suono, preset e calibrazione. Periferiche e programmi restano dove sono.
- **Privacy.** Dopo l'installazione l'app non contatta nessun server. Su Windows il programma di installazione può scaricare [WebView2 di Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/), che disegna la finestra, se nel sistema manca.

## Limiti noti

- **I flussi Dolby Atmos e DTS:X** non vengono decodificati. I lettori devono mandare canali normali (PCM), quindi spegni il passthrough.
- **I servizi protetti** come Netflix potrebbero restare muti su Windows e macOS. Non ancora provato: se succede, escludi il programma.
- **Su Windows il primo istante di un programma** non viene elaborato: l'app interviene quando sente qualcosa, e poi resta.
- **Un programma che ne avvia altri** (per esempio un launcher di giochi) su Windows viene elaborato insieme a loro. Se escludi uno di quelli, resta escluso anche il launcher.
- **Registrazioni su Windows.** I programmi che registrano soltanto l'audio del computer non vengono toccati. Chi registra *un altro programma* lo sente 80 dB più piano mentre Sweet Spot è attivo.
- **Preleva da su Windows** usa funzioni che Microsoft non documenta, come altri programmi audio. Un aggiornamento di Windows potrebbe romperle.

## Cosa è stato provato

| | Stato |
|---|---|
| Motore audio | ✅ Confrontato con quello dell'estensione su 160 impostazioni a caso: stessi campioni |
| Linux, PipeWire con periferiche simulate da stereo a 5.1.4: includere ed escludere programmi, cambiare periferica, spegnere | ✅ Provato, a ogni modifica |
| Windows senza cavo: livelli, 5.1, mixer volume, scelta dei programmi, volumi ripristinati dopo un blocco o uno spegnimento, attesa mentre un programma tiene la periferica in modalità esclusiva, rifiutarla su richiesta, ritardo aggiunto | ✅ Provato sulle macchine di GitHub con periferiche simulate, a ogni modifica |
| PC Windows con una soundbar vera, 5.1: prova canali, stereo da YouTube a 5.1, file 5.1 veri in foobar2000 e un film con audio AC3 5.1 nell'app desktop di Jellyfin (passthrough spento), riconosciuti subito | 👤 Funziona secondo un utente |
| Lettori video veri su Windows che anticipano l'audio | Vedi [Labbra a tempo](#labbra-a-tempo) |
| Programma di installazione Windows: per un utente, per tutti, dall'uno all'altro, aggiornamento, rimozione | ✅ Provato sulle macchine di GitHub, a ogni modifica |
| Windows con *Preleva da* | ✅ Come sopra |
| macOS 26, con una periferica virtuale: livelli, scelta dei programmi | ✅ Provato sulle macchine di GitHub. Non ancora su un Mac vero |
| Pacchetti per Windows, macOS e Linux (AppImage) | ✅ Installati e aperti |
| Sorgenti con più di due canali su macOS | ❌ Non ancora provate |
| Cuffie vere, e periferiche vere su Linux e macOS | ❌ Non ancora provate |

## Compilarla

Servono Rust e Node.js. Su Linux anche `libpipewire-0.3-dev`, `clang` e `libwebkit2gtk-4.1-dev`.

```sh
cd desktop
cargo test --release                      # il motore, confrontato campione per campione con l'estensione
python3 test/linux.py                     # tutto il percorso su periferiche finte (dopo cargo build --release --examples)
cd app && mkdir -p web && npx @tauri-apps/cli@2 build
```

| Percorso | Cosa fa |
|---|---|
| `desktop/core` | Il motore audio |
| `desktop/sys` | PipeWire, Core Audio e WASAPI |
| `desktop/app` | Finestra, icona, pacchetti. Il pannello viene da `ui/` |
