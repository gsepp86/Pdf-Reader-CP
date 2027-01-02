# PDF Reader CP 3.18

🇬🇧 [English version](README.en.md)

## Anteprima

![Finestra di stampa compatta con impostazioni extra a tendina](docs/screenshots/stampa-impostazioni-extra.png)

![Compilazione di un modulo PDF](docs/screenshots/modulo-pdf.png)


**Lettore PDF avanzato con gestione multi-scheda e strumenti professionali di stampa.**

PDF Reader CP è un programma open source sviluppato da **Peppe CP con l'aiuto dell'intelligenza artificiale**, progettato per rendere la lettura, la gestione e soprattutto la stampa di documenti PDF più semplice, veloce e flessibile.

Realizzato in **Rust**, con interfaccia grafica egui e motore PDFium, offre un ambiente di lavoro intuitivo, con documenti organizzati in schede e strumenti di stampa avanzati.

La sua caratteristica principale è la possibilità di gestire e stampare grandi quantitativi di PDF, anche contemporaneamente, con controllo dettagliato su pagine, copie, disposizione, dimensioni e impostazioni della stampante.

## ❤️ Supporta il progetto

#### Se vuoi contribuire al mio lavoro visto il tempo che ti farò risparmiare quando stampi tanti file ti lascio in basso il pulsante per contribuire anche con una piccola donazione simbolica visto che una app così utile gratis per sempre non la trovi ovunque apprezzo il gesto ;-)

<a href="https://paypal.me/PeppeCP"><img src="https://img.shields.io/badge/Donate-PayPal-blue.svg?logo=paypal&style=for-the-badge" alt="Donate via PayPal" width="220"></a>


## ✨ Funzionalità principali

### 📚 Lettura e gestione dei PDF
- Apertura di più documenti PDF contemporaneamente tramite schede.
- Interfaccia compatta con barra superiore dedicata ai documenti e ai comandi principali.
- Apertura dei PDF tramite trascinamento direttamente nella finestra.
- Supporto per documenti protetti da password.
- Richiesta della password all'apertura e gestione degli errori di autenticazione.
- Chiusura delle singole schede o di tutti i documenti.
- Riordino delle schede tramite trascinamento.
- Numerazione delle schede quando i documenti aperti sono numerosi.
- Apertura dei PDF in una nuova scheda anche tramite doppio clic, comando Apri con o riga di comando.
- Gestione a istanza unica: i nuovi documenti vengono inseriti nella finestra già aperta.
- Possibilità di aprire i documenti in secondo piano senza interrompere il lavoro corrente.

### 🔎 Navigazione e strumenti di visualizzazione
- Miniature di tutte le pagine nella colonna laterale.
- Navigazione diretta tramite clic sulle miniature.
- Aggiornamento automatico delle anteprime durante lo scorrimento.
- Visualizzazione di due pagine affiancate.
- Ricerca del testo all'interno del PDF con evidenziazione dei risultati.
- Navigazione tra i risultati di ricerca, anche tra pagine differenti.
- Selezione e copia del testo contenuto nei PDF.
- Supporto alla selezione tramite mouse e tastiera.
- Strumento mano per spostare liberamente la pagina.
- Zoom tramite rotellina del mouse.
- Navigazione tramite frecce direzionali, PagSu e PagGiu.
- Scorrimento continuo tra le pagine con mouse e touchpad.
- Modalità schermo intero.

### 🖨️ Stampa avanzata
Una delle caratteristiche più complete di PDF Reader CP è il sistema di stampa, pensato anche per chi deve elaborare numerosi documenti ogni giorno.

- Stampa del documento corrente.
- Stampa immediata con le ultime impostazioni utilizzate.
- Stampa di tutti i PDF aperti con un unico comando (**STAMPA TUTTO**).
- Anteprima dettagliata prima della stampa.
- Impostazioni e anteprima affiancate nella finestra di stampa.
- Numero di copie personalizzabile.
- Fronte/retro **verticale** (rilegatura sul lato lungo), **orizzontale** (rilegatura sul lato corto) o **Fronte** (come è impostato il driver): la scelta segue da sola le impostazioni del driver, sia nella finestra Stampa sia con **Stampa subito**, e con il fronte/retro orizzontale l'anteprima si ruota.
- Stampa fascicolata o non fascicolata.
- Intervallo di pagine personalizzato.
- Modalità **Escludi**, per stampare tutte le pagine tranne quelle selezionate.
- Possibilità di ripetere le pagine all'interno dello stesso intervallo.
- Supporto a espressioni come `1,1`, `2x3` e `1-3x2`.
- Disposizione di 1, 2, 4, 6, 9 o 16 pagine per foglio.
- Stampa di poster con suddivisione in 2×2, 3×3 o 4×4 fogli.
- Sovrapposizione regolabile dei bordi per facilitare il ritaglio e l'assemblaggio dei poster.
- Adattamento automatico alla pagina.
- Stampa a dimensioni reali (100%).
- Proporzione personalizzata dal 25% al 200%.
- Rotazione e centratura della pagina.
- Spostamento personalizzato sull'asse X e Y, con valori espressi in millimetri.
- Posizionamento tramite trascinamento o clic direttamente sull'anteprima.
- Pulsante per ripristinare il centraggio.

### 🗂️ STAMPA TUTTO e stampa a gruppo
Una funzione particolarmente utile per chi deve stampare grandi quantitativi di documenti differenti.

- Stampa sequenziale di tutti i PDF aperti.
- Riepilogo immediato di schede, pagine totali, fogli per copia, numero di copie e totale fogli.
- Visualizzazione delle informazioni relative alla stampante e alla modalità colore.
- Stampa rispettando l'ordine delle schede.
- Possibilità di modificare le impostazioni prima di avviare il lavoro.
- Opzione per utilizzare una copia per ciascun documento.
- **Stampa a gruppo:** possibilità di selezionare pagine specifiche da documenti differenti e unirle nello stesso lavoro di stampa.
- Possibilità di affiancare due pagine provenienti anche da PDF differenti sullo stesso foglio.
- Gestione delle stampe fascicolate e non fascicolate.

### ⚡ Stampa in background
- La finestra di stampa si chiude automaticamente dopo l'avvio.
- I lavori vengono avviati in background.
- Possibilità di continuare a utilizzare il programma durante la stampa.
- Indicatore di avanzamento con informazioni su fogli e documenti.
- Attesa di **3 secondi** per **Stampa subito**, con il riepilogo e il pulsante **ANNULLA** ben visibili vicino al tasto.
- Pulsante **Non mostrare più** nell'avviso (o l'opzione in *Impostazioni > Conferme*): senza avviso la stampa parte subito.
- Pulsante per annullare un lavoro ancora in elaborazione.
- Possibilità di avviare più lavori senza dover attendere il completamento di quello precedente.

### 📄 Salva in PDF
PDF Reader CP integra una funzione di esportazione PDF senza necessità di utilizzare stampanti virtuali.

Sono disponibili due modalità:

**1. Testo selezionabile – pagine originali**
- Crea un nuovo PDF copiando le pagine originali.
- Mantiene il testo selezionabile e ricercabile.
- Conserva font e immagini originali.
- Evita la rasterizzazione delle pagine.
- Genera normalmente file più leggeri.
- Rispetta intervalli, esclusioni, ordine e copie.

**2. PDF identico alla stampa**
- Esporta il risultato come immagine delle pagine stampate.
- Rispetta pagine per foglio e modalità poster.
- Applica scala, rotazione, colore, luminosità, contrasto e inversione.
- Mostra l'avanzamento durante le elaborazioni più lunghe.
- Consente di annullare l'operazione.

Non è necessario installare Microsoft Print to PDF o altre stampanti virtuali.

### 🎨 Colore, luminosità, contrasto e inversione
- Stampa a colori.
- Modalità automatica.
- Bianco e nero (scala di grigi).
- Regolazione della luminosità tramite cursore Scuro/Chiaro.
- Regolazione indipendente del contrasto.
- Regolazione dei colori tramite cursore Tenui/Vivi, disponibile con **Colori** e **Automatico**: a -100 la stampa diventa in scala di grigi, a +100 le tinte sono più vive.
- Pulsante **Inverti i colori** per stampare le pagine come un negativo (bianco su nero), valido anche per il bianco e nero.
- Anteprima aggiornata con le impostazioni selezionate.
- Pulsante per azzerare luminosità, contrasto, colori e inversione.

Particolarmente utile per migliorare la leggibilità delle scansioni sbiadite o con contrasto insufficiente, per rendere più vivaci le tinte di una foto e per risparmiare toner con documenti dallo sfondo scuro.

### ⚙️ Gestione delle stampanti
- Elenco delle stampanti installate nel sistema, ordinato alfabeticamente.
- Selezione della stampante da utilizzare.
- Accesso alle proprietà e alle impostazioni avanzate del driver.
- Supporto alle preferenze del driver, tra cui fronte/retro, vassoi, qualità, colore e finitura.
- Utilizzo delle impostazioni predefinite della stampante.
- Riepilogo delle principali opzioni, come colore e fronte/retro.
- Memorizzazione delle preferenze per ciascuna stampante.

### 🔧 Impostazioni personalizzabili
La finestra Impostazioni consente di configurare il comportamento del programma.

**Generale**
- Lingua italiana o inglese.
- Avvio della finestra ingrandita.
- Apertura in secondo piano.
- Scelta dello strumento iniziale.
- Scelta della visualizzazione iniziale.
- Miniature, pagine affiancate o ripristino dell'ultima visualizzazione utilizzata.
- Salvataggio automatico delle preferenze.

**Stampa**
- Stampante predefinita.
- Numero di copie.
- Pagine per foglio.
- Modalità colore.
- Conferma prima della stampa di più copie.
- Scelta tra ultime impostazioni utilizzate e impostazioni predefinite personali.
- Ripristino delle impostazioni standard all'avvio, con possibilità di disattivarlo.

Le preferenze vengono salvate nel file `settings.json`.

### ⌨️ Scorciatoie da tastiera

| Combinazione | Funzione |
|---|---|
| `Ctrl + O` | Apri PDF |
| `Ctrl + P` | Stampa con anteprima |
| `Ctrl + Shift + P` | Stampa subito |
| `Ctrl + F` | Cerca nel PDF |
| `Ctrl + Tab` | Scheda successiva |
| `Ctrl + Shift + Tab` | Scheda precedente |
| `Ctrl + W` | Chiudi scheda |
| `Ctrl + ,` | Impostazioni |
| `Ctrl + C` | Copia testo selezionato |
| `Ctrl + A` | Seleziona tutto il testo della pagina |
| `F11` | Schermo intero |
| `Frecce / PagSu / PagGiu` | Navigazione tra le pagine |
| `Ctrl + rotellina` | Zoom |

Altri comandi sono disponibili direttamente nei menu e nelle barre degli strumenti.

### 🚀 Prestazioni e usabilità
- PDF mantenuti in memoria per una navigazione più fluida.
- Ridisegno delle pagine ottimizzato durante zoom e ridimensionamento.
- Anteprima di stampa ottimizzata per evitare ricalcoli inutili.
- Finestre di dialogo spostabili liberamente.
- Barra delle schede con scorrimento automatico quando necessario.
- Interfaccia compatta e organizzata.
- Finestra principale avviata ingrandita.

## 🆕 Novità della versione 3.18.5
- **Avvio anche su PC senza runtime Visual C++**: il programma non richiede più VCRUNTIME140.dll, quindi si apre anche su computer Windows appena installati o senza le librerie Microsoft aggiuntive.

## 🆕 Novità della versione 3.18.4
- **Protezione con password al salvataggio**: quando salvi un PDF compare una piccola finestra con la spunta «Proteggi con password» (non attiva di partenza). Se la attivi, il file salvato si apre solo con la password scelta (cifratura AES-256); dopo l'apertura stampa, copia e modifica restano consentite.

## 🆕 Novità della versione 3.18
- **Tastiera nelle finestre**: **Invio** conferma l'azione principale (per esempio Stampa), **Esc** annulla o chiude, **Tab** e **Maiusc+Tab** si spostano tra campi e pulsanti con il fuoco ben visibile. Invio non attiva mai da solo azioni distruttive; nei campi di testo su una riga conferma solo il campo, senza stampare.
- Versione del programma portata alla 3.18.

## 🆕 Novità della versione 3.17
- **STAMPA TUTTO più semplice**: finestra sobria con caratteri moderati; le copie che stanno per essere stampate sono in una sezione separata a sinistra e il **totale dei fogli** è in grande a destra, così si vede subito quanto verrà stampato.
- **Unione di pagine tra schede nella stampa normale**: nella finestra **Stampa** si scelgono le pagine di ogni scheda aperta (per esempio pagina 1 di un file e pagina 4 di un altro) e si possono stampare insieme (**Stampa gruppo**) oppure unire in un nuovo PDF (**Unisci in PDF**), anche con 2, 4, 6, 9 o 16 pagine per foglio.
- **Finestra di stampa regolata sul foglio**: se il foglio è orizzontale la finestra si allarga e l'anteprima è orizzontale e dritta, con le pagine affiancate; se è verticale resta come prima.
- **Ingrandimento e riduzione personalizzati dal 10% al 400%**, con spostamento della pagina nel foglio anche fuori dai margini: la parte fuori viene tagliata, utile per ingrandire solo la zona che serve. Funziona anche con più pagine per foglio.
- **Condividi nel menu File**: copia il file per incollarlo in WhatsApp o in una e-mail, apre WhatsApp o la posta, copia il percorso e mostra il file nella cartella.
- Versione del programma portata alla 3.17.

## 🆕 Novità della versione 3.16
- **Installazione diretta dalla finestra Info**: accanto al link di GitHub c'è il nuovo tasto **Installa l'ultima versione**. Scarica da solo l'installer della versione più recente e lo avvia, senza dover aprire il sito GitHub; chiede conferma, perché il programma si chiude per aggiornare i file.
- **Aggiornamento in un clic**: quando **Cerca aggiornamenti** trova una versione più recente compare **Installa la versione X**, che scarica e avvia l'installer allo stesso modo.
- Versione del programma portata alla 3.16.

## 🆕 Novità della versione 3.15
- **Fronte/retro automatico anche con «Stampa subito»**: come nella finestra Stampa, la scelta segue le impostazioni del driver e il programma non forza più una sola facciata. Se il driver stampa fronte/retro, **Stampa subito** stampa fronte/retro verticale o orizzontale secondo il driver.
- **Lettura del fronte/retro più affidabile**: il lato di rilegatura viene letto dal driver anche quando il driver non lo dichiara tra i campi standard delle sue impostazioni, così il pulsante giusto viene spuntato più spesso.
- **Impostazioni del driver prese da Windows**: fronte/retro e orientamento vengono letti dalla configurazione salvata da Windows per la stampante, non solo dai valori predefiniti del driver. Se il driver è già impostato su fronte/retro orizzontale, la finestra Stampa seleziona subito **Orizzontale** con l'anteprima ruotata e anche **Stampa subito** segue quella scelta.
- **Anteprima orizzontale già all'apertura**: se il driver è impostato su fronte/retro orizzontale, aprendo la finestra Stampa il pulsante **Orizzontale** è già selezionato e l'anteprima è subito ruotata, senza doverlo scegliere a mano. La scelta si aggiorna a ogni apertura della finestra, cambiando stampante o modificando le proprietà del driver.
- **Note della release complete**: la pagina della release elenca ora tutte le funzioni del programma e il README è aggiornato.
- Versione del programma portata alla 3.15.

## 🆕 Novità della versione 3.14
- **Fronte/retro più semplice**: in **Stampa…**, nel riquadro della stampante, l'opzione **Come il driver** è stata tolta. Restano **Fronte** (solo facciata), **Verticale** (rilegatura sul lato lungo, come un libro) e **Orizzontale** (rilegatura sul lato corto, come un blocco a fisarmonica).
- **Scelta automatica dal driver**: aprendo la finestra di stampa il pulsante giusto è già spuntato in base a come è impostato il driver (se il driver è su fronte/retro orizzontale viene spuntato **Orizzontale**, se è verticale **Verticale**, se stampa una sola facciata **Fronte**). Cambiando stampante o aprendo **Impostazioni driver stampante…** la scelta si aggiorna da sola; resta comunque modificabile a mano.
- **Anteprima ruotata**: con il fronte/retro **Orizzontale** l'anteprima del foglio viene ruotata di 90°, così si vede subito come la pagina si presenta sul foglio.
- **Dimensioni reali (100%) predefinite**: la scala di stampa parte da **Dimensioni reali (100%)** invece di «Adatta alla pagina», per mantenere invariata la formattazione delle pagine. Resta possibile scegliere «Adatta alla pagina» o «Proporzione personalizzata».
- Versione del programma portata alla 3.14.

## 🆕 Novità della versione 3.13
- **Fronte/retro verticale o orizzontale**: in **Stampa…**, nel riquadro della stampante, si sceglie il fronte/retro tra **Verticale** (rilegatura sul lato lungo, come un libro) e **Orizzontale** (rilegatura sul lato corto, come un blocco a fisarmonica), oltre a **Come il driver**. La scelta vale per l'anteprima, per la stampa, per **Stampa subito**, per **STAMPA TUTTO**, per la stampa a gruppo e per le impostazioni predefinite personali.
- Versione del programma portata alla 3.13.

## 🆕 Novità della versione 3.12
- **Regolazione dei colori**: in **Stampa… > Colore, luminosità, contrasto e inversione** c'è il nuovo cursore **Colori** (Tenui/Vivi), accanto a Scuro-Chiaro e Contrasto. Vale con **Colori** e **Automatico**: a -100 la stampa diventa in scala di grigi, a 0 resta come il PDF, a +100 le tinte sono più vive. Con **Bianco e nero** il cursore è disattivato, perché non ci sono colori da regolare.
- **Inverti i colori**: nuovo tasto **Inverti i colori (negativo)**, valido in tutte le modalità, compreso il **bianco e nero**: le pagine si stampano come un negativo, con il bianco che diventa nero. Utile per risparmiare toner o per documenti dallo sfondo scuro.
- Le nuove regolazioni si vedono subito nell'anteprima e valgono per la stampa e per il PDF immagine di **Salva in PDF…**; il tasto **Azzera** riporta a zero luminosità, contrasto e colori e toglie l'inversione.
- Versione del programma portata alla 3.12.

## 🆕 Novità della versione 3.11
- **La finestra di stampa prende più spazio orizzontale**: nelle impostazioni di stampa le impostazioni e l'anteprima del foglio sono affiancate, così la finestra è più larga e non è più lunga.

## 🆕 Novità della versione 3.10
- **Avviso di «Stampa subito» più visibile e più lungo**: il riepilogo che compare sotto il tasto ora è più grande e chiaro, con il conto alla rovescia e un pulsante **ANNULLA** in evidenza; il tempo per annullare passa da 2 a **3 secondi**.
- **Pulsante «Non mostrare più»**: nell'avviso c'è il nuovo pulsante per non mostrare più l'attesa nelle stampe successive. La stampa parte subito, senza aspettare ogni volta: utile quando le schede aperte sono tante e si stampa spesso.
- Premendolo, anche la stampa già in attesa parte subito; l'avviso si riattiva da **Impostazioni > Conferme** (*Mostra l'avviso di annullamento per 3 secondi prima di «Stampa subito»*).

## 🆕 Novità della versione 3.9
- **Attesa solo per Stampa subito**: **Stampa subito** parte dopo 2 secondi e intanto compare, piccolino subito sotto il tasto (in alto a destra), il riepilogo di cosa sta per stampare: pagine, fogli per copia e copie, totale fogli e stampante, con il pulsante **Annulla** se il tasto è stato premuto per sbaglio.
- **Stampa…** e **STAMPA TUTTO** (e la stampa a gruppo) partono subito, senza attendere i 2 secondi.
- In basso a destra resta il piccolo avviso con l'avanzamento e **Annulla** delle stampe già partite.

## 🆕 Novità della versione 3.8
- **Corretto l'avvio ingrandito**: con «Avvia sempre ingrandita» la finestra ora si apre già ingrandita fin dal primo istante, senza ridimensionamenti visibili, come i programmi compilati con altri linguaggi.
- La finestra non ripristina più una dimensione salvata che poteva ignorare l'opzione di avvio ingrandito.

## 🆕 Novità della versione 3.7
- Salvataggio in PDF con mantenimento del testo selezionabile e ricercabile.
- Copia delle pagine originali senza rasterizzazione.
- Esportazione alternativa come immagine identica alla stampa.
- Miglioramenti alla gestione della stampa multipla.
- Supporto ai PDF protetti da password.
- Miglioramenti alla gestione delle finestre e delle operazioni in background.

## 💻 Requisiti
- Windows 10 / Windows 11 a 64 bit.
- Libreria PDFium, scaricata automaticamente durante la compilazione.
- Stampante installata nel sistema per utilizzare le funzioni di stampa.

## 📥 Installazione e compilazione

**Metodo 1 – Creazione dell'installer direttamente su Windows**

1. Installa Rust da https://rustup.rs
2. Scarica o clona il repository.
3. Esegui `build.bat`.
4. Lo script scarica automaticamente PDFium e Inno Setup, se necessari.
5. Al termine troverai l'installer nella cartella `dist`.

**Metodo 2 – Compilazione tramite GitHub Actions**

1. Carica il progetto su GitHub.
2. Apri la sezione Actions.
3. Seleziona il workflow **Crea installer**.
4. Avvia Run workflow.
5. Scarica l'installer dagli Artifacts al termine della compilazione.

Il workflow può anche allegare automaticamente l'installer alla release quando viene indicato un tag di versione.

## 🌍 Open Source
PDF Reader CP è un progetto sviluppato da Peppe CP con il supporto dell'intelligenza artificiale.

Il progetto nasce con l'obiettivo di mettere a disposizione uno strumento pratico e completo per la lettura e soprattutto la gestione della stampa di documenti PDF, riducendo i tempi di lavoro e semplificando le operazioni ripetitive.

Repository GitHub:
https://github.com/gsepp86/Pdf-Reader-CP
