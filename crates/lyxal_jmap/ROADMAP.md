# Feuille de route — `lyxal_jmap`

Évolutions à venir. L'état actuel est décrit par le [`README.md`](README.md).

* **Contacts et agendas** (sous-lots 20g-2 à 20j,
  [`plan des agendas`](../lyxal_calendar/implementation_plan.md)) : premiers services après le
  courrier. `fromAccountId` d'une copie (`/copy`) qui désigne le compte personnel commun reste à
  traduire avec la première méthode qui en a besoin.
* **Notifications de plusieurs services** (20j) : une connexion EventSource ou WebSocket suit
  aujourd'hui le seul compte de courrier.
* **Fuzzing** : une heure par cible au lot 21.
