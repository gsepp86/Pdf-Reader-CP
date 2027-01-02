# Changelog

## 3.18.5 — avvio senza runtime Visual C++ (2027-01-02)

- **Avvio anche su PC senza runtime Visual C++**: il programma non richiede più VCRUNTIME140.dll, quindi si apre anche su computer Windows appena installati o senza le librerie Microsoft aggiuntive.

## 3.18.4 — protezione con password al salvataggio (2026-12-29)

- **Protezione con password al salvataggio**: quando salvi un PDF compare una piccola finestra con la spunta «Proteggi con password» (non attiva di partenza). Se la attivi, il file salvato si apre solo con la password scelta (cifratura AES-256); dopo l'apertura stampa, copia e modifica restano consentite.

## 3.18.3 — campi a tendina nei moduli (2026-12-28)

- La scelta nei campi a tendina (combo/list) dei moduli viene scritta nel campo vero del PDF, leggibile anche dai sistemi automatici come con Adobe.

## 3.18.2 — compilazione moduli PDF (2026-12-28)

- Compilazione dei moduli PDF (AcroForm): clic su un campo testo o scelta per scrivere/scegliere il valore, checkbox e radio si commutano al clic. I valori si vedono in anteprima, si stampano anche senza salvare e si salvano in una copia (originale mai sovrascritto). Scritte in inglese se la lingua è inglese.

## 3.18.1 — stampa come PDF Pro CP (2026-12-28)

- Numeri dei fogli in anteprima tutti visibili e scorrevoli, totale scritto grande sotto.
- «Impostazioni extra» a tendina (unione schede, poster, colore, salva in PDF), chiusa di default.
- Anteprima orizzontale più piccola.

## PDF Reader CP 3.18

### Novità
- **Tastiera nelle finestre**: **Invio** conferma l'azione principale (per esempio Stampa), **Esc** annulla o chiude, **Tab** e **Maiusc+Tab** si spostano tra campi e pulsanti con il fuoco ben visibile. Invio non attiva mai da solo azioni distruttive; nei campi di testo su una riga conferma solo il campo, senza stampare.
- Versione del programma portata alla 3.18.

## PDF Reader CP 3.17
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **STAMPA TUTTO più semplice**: finestra sobria con caratteri moderati; le copie che stanno per essere stampate sono in una sezione separata a sinistra e il **totale dei fogli** è in grande a destra, così si vede subito quanto verrà stampato.
- **Unione di pagine tra schede nella stampa normale**: nella finestra **Stampa** si scelgono le pagine di ogni scheda aperta (per esempio pagina 1 di un file e pagina 4 di un altro) e si possono stampare insieme (**Stampa gruppo**) oppure unire in un nuovo PDF (**Unisci in PDF**), anche con 2, 4, 6, 9 o 16 pagine per foglio.
- **Finestra di stampa regolata sul foglio**: se il foglio è orizzontale la finestra si allarga e l'anteprima è orizzontale e dritta, con le pagine affiancate; se è verticale resta come prima.
- **Ingrandimento e riduzione personalizzati dal 10% al 400%**, con spostamento della pagina nel foglio anche fuori dai margini: la parte fuori viene tagliata, utile per ingrandire solo la zona che serve. Funziona anche con più pagine per foglio.
- **Condividi nel menu File**: copia il file per incollarlo in WhatsApp o in una e-mail, apre WhatsApp o la posta, copia il percorso e mostra il file nella cartella.
- Versione del programma portata alla 3.17.

## PDF Reader CP 3.16
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Installazione diretta dalla finestra Info**: accanto al link di GitHub c'è il nuovo tasto **Installa l'ultima versione**. Scarica da solo l'installer della versione più recente e lo avvia: non serve aprire il sito GitHub. Chiede conferma, perché PDF Reader CP si chiude per aggiornare i file.
- Il tasto si usa anche quando **Cerca aggiornamenti** trova una versione più recente: al posto di «Apri la pagina per scaricarla» c'è **Installa la versione X**.
- Versione del programma portata alla 3.16.

## PDF Reader CP 3.15
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Fronte/retro automatico anche con «Stampa subito»**: la scelta segue le impostazioni del driver come nella finestra Stampa e il programma non forza più una sola facciata; se il driver stampa fronte/retro, la stampa subito usa il fronte/retro del driver.
- **Lettura del fronte/retro più affidabile**: il lato di rilegatura viene letto dal driver anche quando il driver non lo segnala tra i campi standard del DEVMODE.
- **Impostazioni del driver prese da Windows**: fronte/retro e orientamento vengono letti dal DEVMODE salvato da Windows per la stampante (per-utente, poi globale). Con il driver già impostato su fronte/retro orizzontale la finestra Stampa seleziona **Orizzontale**, ruota subito l'anteprima e «Stampa subito» usa la stessa impostazione.
- **Anteprima orizzontale già all'apertura**: con il driver impostato su fronte/retro orizzontale il pulsante **Orizzontale** è già spuntato e l'anteprima è ruotata subito, senza scelta manuale. L'aggiornamento avviene a ogni apertura della finestra Stampa, cambiando stampante o modificando le impostazioni del driver.
- **Note della release**: la descrizione della release elenca tutte le funzioni del programma (file `RELEASE_NOTES.md`), README aggiornato.
- Versione del programma portata alla 3.15.

## PDF Reader CP 3.14
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Fronte/retro senza «Come il driver»**: in **Stampa…**, nel riquadro della stampante, restano solo **Fronte** (solo facciata), **Verticale** (rilegatura sul lato lungo) e **Orizzontale** (rilegatura sul lato corto).
- **Scelta automatica dal driver**: aprendo la finestra di stampa il pulsante del fronte/retro è già spuntato secondo le impostazioni salvate nel driver (fronte/retro orizzontale → **Orizzontale**, verticale → **Verticale**, una sola facciata → **Fronte**). L'aggiornamento avviene anche cambiando stampante o modificando le proprietà del driver, e la scelta resta modificabile a mano.
- **Anteprima ruotata con il fronte/retro orizzontale**: il foglio nell'anteprima viene ruotato di 90°, così si vede subito la disposizione della pagina sul foglio.
- **Dimensioni reali (100%) come scala predefinita**: la stampa parte da **Dimensioni reali (100%)** invece di «Adatta alla pagina», per non alterare la formattazione delle pagine. Le altre scelte restano disponibili.
- Versione del programma portata alla 3.14.

## PDF Reader CP 3.13
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Fronte/retro verticale o orizzontale**: in **Stampa…**, nel riquadro della stampante, il fronte/retro si sceglie tra **Verticale** (rilegatura sul lato lungo, come un libro), **Orizzontale** (rilegatura sul lato corto, come un blocco a fisarmonica) e **Come il driver**.
- La scelta viene salvata con le altre impostazioni, quindi vale per **Stampa subito**, per **STAMPA TUTTO**, per la stampa a gruppo e per le impostazioni predefinite personali.
- Versione del programma portata alla 3.13.

## PDF Reader CP 3.12
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Regolazione dei colori in stampa**: in **Stampa… > Colore, luminosità, contrasto e inversione** c'è il nuovo cursore **Colori** (Tenui/Vivi) accanto a Scuro-Chiaro e Contrasto. Vale con **Colori** e **Automatico**: a -100 la stampa diventa in scala di grigi, a 0 resta come il PDF, a +100 le tinte sono più vive. Con **Bianco e nero** il cursore è disattivato, perché il grigio non ha colori da regolare.
- **Inverti i colori**: nuovo tasto **Inverti i colori (negativo)**, valido in tutte le modalità, compreso il bianco e nero: le pagine vengono stampate come un negativo (il bianco diventa nero e viceversa), utile per risparmiare toner o per documenti dallo sfondo scuro.
- Le nuove regolazioni si vedono subito nell'anteprima e valgono per la stampa e per il **PDF immagine** di **Salva in PDF…**; la finestra **STAMPA TUTTO** segnala quando i colori sono invertiti.
- Il tasto **Azzera** ora riporta a zero luminosità, contrasto e colori e toglie l'inversione.
- Versione del programma portata alla 3.12.

## PDF Reader CP 3.11
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **La finestra di stampa prende più spazio orizzontale**: nelle impostazioni di stampa le impostazioni e l'anteprima del foglio sono affiancate, così la finestra è più larga e non è più lunga.
- **Finestra di stampa compatta in due colonne**: a sinistra tutte le impostazioni in riquadri della stessa larghezza (stampante con copie, fascicola e intervallo pagine nello stesso riquadro, pagine per foglio e scala, poster, colore, salva in PDF) con testi essenziali, a destra l'anteprima del foglio più bassa: la finestra resta contenuta in altezza e i pulsanti **Stampa**, **Salva in PDF…** e **Annulla** sono sempre visibili, senza scorrere.
- Versione del programma portata alla 3.11.

## PDF Reader CP 3.10
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Avviso di «Stampa subito» più visibile e più lungo**: il riepilogo che compare sotto il tasto ora è più grande e chiaro, con il conto alla rovescia e un pulsante **ANNULLA** in evidenza; il tempo per annullare passa da 2 a **3 secondi**.
- **Pulsante «Non mostrare più»**: nell'avviso c'è il nuovo pulsante per non mostrare più l'attesa nelle stampe successive. La stampa parte subito, senza aspettare ogni volta: utile quando le schede aperte sono tante e si stampa spesso.
- Premendolo, anche la stampa già in attesa parte subito; l'avviso si riattiva da **Impostazioni > Conferme** (*Mostra l'avviso di annullamento per 3 secondi prima di «Stampa subito»*).
- Versione del programma portata alla 3.10.

## PDF Reader CP 3.9
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Attesa solo per Stampa subito**: **Stampa subito** parte dopo 2 secondi e intanto compare, piccolino subito sotto il tasto (in alto a destra), il riepilogo di cosa sta per stampare: pagine, fogli per copia e copie, totale fogli e stampante, con il pulsante **Annulla** se il tasto è stato premuto per sbaglio.
- **Stampa…** e **STAMPA TUTTO** (e la stampa a gruppo) partono subito, senza attendere i 2 secondi.
- In basso a destra resta il piccolo avviso con l'avanzamento e **Annulla** delle stampe già partite.
- Versione del programma portata alla 3.9.

## PDF Reader CP 3.8
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Corretto l'avvio ingrandito**: selezionando **Avvia sempre ingrandita** in *Impostazioni > Generale*, la finestra ora si apre già ingrandita fin dal primo istante, senza che venga prima mostrata ridotta e poi allargata.
- La finestra non ripristina più una dimensione salvata da una sessione precedente che poteva ignorare l'opzione di avvio ingrandito.
- Versione del programma portata alla 3.8.

## PDF Reader CP 3.7
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Testo selezionabile nel PDF salvato**: in **Stampa…** c'è la nuova opzione **Testo selezionabile (pagine originali)**, attiva di default. Con «Salva in PDF…» le pagine vengono copiate così come sono (con PDFium) in un nuovo PDF: il testo resta **selezionabile e ricercabile**, i font e le immagini originali restano intatti e il file è molto più leggero di un PDF immagine.
- Vengono rispettati intervallo pagine (compreso **Escludi**), ordine delle pagine e copie; il PDF con testo è un foglio per pagina, senza riduzioni o ritocchi.
- Togliendo la spunta (o con più pagine per foglio, poster attivo, scala personalizzata o colore/luminosità/contrasto) il PDF viene salvato come immagine identica alla stampa, come nella versione 3.6; la finestra spiega quale dei due modi viene usato.
- Versione del programma portata alla 3.7.

## PDF Reader CP 3.6
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Salva in PDF**: nella finestra **Stampa…** c'è il nuovo tasto **Salva in PDF…**. Invece di mandare il lavoro alla stampante, il programma chiede dove salvare il file e crea un PDF con gli stessi fogli dell'anteprima: stesse pagine (compreso **Escludi**), pagine per foglio, poster, scala, rotazione, colore, luminosità e contrasto, copie.
- Non serve il driver **Microsoft Print to PDF** né una stampante virtuale (funziona anche senza stampanti installate): il PDF viene scritto direttamente dal programma, a 300 dpi, ed è pronto da archiviare, inviare o stampare in un secondo momento.
- Durante il salvataggio compare l'avanzamento in basso a destra (con **Annulla**) e alla fine un messaggio con il nome del file creato.
- Versione del programma portata alla 3.6.

## PDF Reader CP 3.5
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Stampa tutte le pagine tranne alcune**: in **Stampa… > Intervallo pagine** c'è il nuovo modo **Escludi**: si scrivono le pagine da saltare (per esempio `3,4` oppure `3-4`) e tutte le altre vengono stampate, con l'indicazione immediata di quante pagine usciranno. Vale anche per **Stampa subito** e **STAMPA TUTTO**, e viene ricordato con le altre impostazioni.
- **Azzera luminosità e contrasto**: nella sezione *Colore, luminosità e contrasto* un solo tasto riporta a zero il cursore Scuro-Chiaro e quello del Contrasto.
- Versione del programma portata alla 3.5.

## PDF Reader CP 3.4
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Sposta la pagina con la proporzione personalizzata**: scegliendo **Proporzione personalizzata** nella finestra **Stampa…** la pagina si può spostare per centrarla come serve. Si trascina con il mouse direttamente sull'anteprima a destra, oppure si clicca su un punto dell'anteprima per centrare lì la pagina; in alternativa si scrivono i valori **X** e **Y** (in mm) accanto alla percentuale. Il pulsante **Centra** riporta lo spostamento a 0.
- Lo spostamento vale sia per l'anteprima sia per la stampa, viene salvato con le altre impostazioni (quindi è usato anche da **Stampa subito** e **STAMPA TUTTO**) e viene azzerato dal ripristino della stampa standard.
- Versione del programma portata alla 3.4.

## PDF Reader CP 3.3
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Lingua inglese nella finestra Impostazioni**: in *Impostazioni > Generale* si sceglie **Italiano** o **English**; la scelta si salva in settings.json e la finestra passa subito alla lingua scelta (Italiano resta la lingua predefinita). La versione del programma resta la 3.3.
- **Preferenze del driver**: scegliendo la stampante, colore (colori/bianco e nero), carta e orientamento seguono le preferenze del driver; la finestra mostra il riepilogo (es. BIANCO E NERO · FRONTE/RETRO).
- **Stampa a gruppo** nella finestra **STAMPA TUTTO**: si scelgono le pagine scheda per scheda (es. pagina 1 del primo file e pagina 3 del secondo) e si uniscono in un unico lavoro, anche in 2 su 1. Nella finestra **Stampa…** la sezione è stata tolta: togliendo la spunta a **Fascicola** i fogli escono già raggruppati.
- **Corretto**: con la stampa in **Bianco e nero** le linee sottili e chiare (griglie, bordi, scansioni sbiadite) sparivano, perché tutto ciò che era chiaro veniva trasformato in bianco puro; ora la stampa in bianco e nero converte in scala di grigi e le linee restano visibili, come con **Automatico** e **Colori**.
- **Corretto**: con il driver della stampante impostato su bianco e nero la finestra di stampa mostrava «Colori» (e viceversa); ora il valore letto dal driver viene riportato nel verso giusto.
- **Anteprima di stampa più nitida**: il foglio viene composto alla risoluzione effettivamente mostrata sullo schermo (circa 1,5× i pixel del riquadro), quindi testo e bordi restano definiti e la texture è anche più leggera.
- **Contrasto di stampa**: nuovo cursore in **Stampa… > Colore, luminosità e contrasto** (meno contrasto per grigi più tenui, più contrasto per neri più decisi), applicato all'anteprima e alla stampa.
- **Finestra di stampa più compatta**: caratteri leggermente ridotti, così le voci scendono meno in basso e la scelta Colori / Automatico / Bianco e nero resta subito visibile.
- **Stampa immediata e in parallelo**: cliccando **Stampa** la finestra si chiude e l'invio parte dopo 2 secondi; nel frattempo si può cambiare scheda o avviare altre stampe, che procedono insieme. In basso a destra restano un piccolo avviso con l'avanzamento e il pulsante **Annulla** per fermare una stampa in caso di errore.
- **STAMPA TUTTO** più grande e chiara: pagine totali, fogli per copia, copie e totale fogli ben visibili, pulsante **AFFIANCA 2 PAGINE** e totale delle copie mostrato subito passando il mouse sull'icona.
- **Mini anteprime delle pagine** accanto al documento: colonna a sinistra con tutte le pagine, clic su una miniatura per saltare alla pagina; si mostrano o nascondono da **File > Visualizzazione pagine**, dove si possono anche **affiancare 2 pagine** per volta.
- **Pagine all'avvio** (Impostazioni > Generale): mini anteprime a sinistra, pagine affiancate oppure come al precedente avvio, con salvataggio automatico della vista scelta.
- La stampa normale continua a dividere i fogli per PDF, come prima.
- Versione del programma portata alla 3.3.

## PDF Reader CP 2.6
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Novità
- **Stampa poster**: una pagina ingrandita e divisa su 2 × 2, 3 × 3 o 4 × 4 fogli, con sovrapposizione regolabile (0-30 mm) per ritagliare e incollare i bordi; anteprima e conteggio dei fogli aggiornati.
- **Cerca aggiornamenti** nella finestra Info: mostra l'ultima versione pubblicata e, se più recente, apre la pagina di download.
- Versione del programma portata alla 2.6.

## PDF Reader CP 2.2
Programma opensource progettato da Peppe CP con l'aiuto della IA.

### Interfaccia
- Barra del titolo unica con schede, icone di stampa, strumenti (seleziona testo / sposta pagina) e comandi della finestra; contorno grigio scuro.
- Schede spostabili con il mouse (STAMPA TUTTO stampa nell'ordine delle schede); numeri sotto le schede quando sono tante; barra di scorrimento sotto le schede.
- Menu File con tutti i comandi, finestra **Impostazioni** salvabili (Ctrl+,), finestra Info con donazione e link al progetto.
- Istanza unica: un altro PDF si apre in una nuova scheda della stessa finestra; opzione "Apri sempre in secondo piano".
- Finestre spostabili (stampa, impostazioni, info).
- **PDF protetti da password**: richiesta della password all'apertura.

### Lettura
- Testo selezionabile e copiabile, ricerca nel PDF (Ctrl+F), cambio pagina scorrendo con rotella o mano, colori corretti, scorrimento piu' fluido.

### Stampa
- Anteprima dettagliata; da 1 a 16 pagine per foglio; scala adatta / 100% / personalizzata; colore, scala di grigi, bianco e nero e chiaro/scuro.
- Impostazioni del driver della stampante (fronte/retro, vassoio...); copie con conferma; pagine ripetute (`1,1`, `2x3`).
- STAMPA TUTTO con richiesta STAMPA / CAMBIA / ANNULLA, totale fogli e avviso copie.
- Stampa in background con cerchio di caricamento e pulsante Annulla.
- Impostazioni all'avvio: ultime usate oppure "le mie predefinite"; ripristino della stampa standard e del driver predefinito.

### Note
- Solo Windows 10/11 a 64 bit. Nei PDF scansionati non c'e' testo da selezionare o cercare. L'installer non e' firmato (avviso SmartScreen).
