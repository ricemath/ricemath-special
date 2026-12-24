*> Paragraphs for the note field. COPY in the PROCEDURE DIVISION.
*> RM-READ-NOTE-U splits RM-U-NOTE into RM-U-NOTE-KIND and RM-U-NOTE-INPUT and
*> fills RM-U-NOTE-TEXT. RM-NOTE-TEXT-U is the text call: it asks the C library
*> for the text of RM-U-NOTE.
       RM-READ-NOTE-U.
           MOVE 0 TO RM-U-NOTE-KIND RM-U-NOTE-INPUT
           MOVE SPACES TO RM-U-NOTE-TEXT
           IF RM-U-STATUS = 0
               DIVIDE RM-U-NOTE BY 256 GIVING RM-U-NOTE-INPUT
                   REMAINDER RM-U-NOTE-KIND
               IF RM-U-NOTE-KIND NOT = 0
                   PERFORM RM-NOTE-TEXT-U
               END-IF
           END-IF.

       RM-NOTE-TEXT-U.
           CALL "rm_special_note_text" USING BY VALUE RM-U-NOTE
               RETURNING RM-U-TEXT-PTR
           SET ADDRESS OF RM-U-TEXT-C TO RM-U-TEXT-PTR
           MOVE 0 TO RM-U-TEXT-N
           INSPECT RM-U-TEXT-C TALLYING RM-U-TEXT-N
               FOR CHARACTERS BEFORE INITIAL X"00"
           MOVE SPACES TO RM-U-NOTE-TEXT
           IF RM-U-NOTE-INPUT > 0 AND RM-U-NOTE-INPUT < 10
               MOVE RM-U-NOTE-INPUT TO RM-U-POS-EDIT
               STRING RM-U-TEXT-C(1:RM-U-TEXT-N) DELIMITED BY SIZE
                   " (input " RM-U-POS-EDIT ")" DELIMITED BY SIZE
                   INTO RM-U-NOTE-TEXT
           ELSE
               MOVE RM-U-TEXT-C(1:RM-U-TEXT-N) TO RM-U-NOTE-TEXT
           END-IF.
