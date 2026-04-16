# 🦀 OxideLedger — Domain Engine for ERP & Event Sourcing

[Français](#français) | [English](#english)

---

<a name="français"></a>
## 🇫🇷 Français

**OxideLedger** est un framework d'infrastructure backend moderne et hautement modulaire, conçu en **Rust**. Il sert de "moteur de domaine" (Domain Engine) pour des systèmes critiques tels que les **ERP**, la **Fintech** ou tout système nécessitant une intégrité absolue des données.

### 🏗️ Architecture Technique
Le projet est structuré en plusieurs crates (modules) pour garantir un couplage faible :

- **`oxide-core`** : Le moteur central gérant la logique d'Event Sourcing, le stockage et la reconstruction d'état.
- **`oxide-types`** : Définition des types de base, des contrats d'agrégats et des métadonnées.
- **`oxide-api`** : Point d'entrée REST (Axum) illustrant l'implémentation concrète pour la gestion de comptes.

### 🚀 Fonctionnalités Clés
1.  **Event Sourcing & CQRS** : Stockage de l'historique complet des faits immuables (événements). L'état actuel est reconstruit dynamiquement.
2.  **Event Store Multi-Backend** : Support pour l'In-Memory et PostgreSQL via `sqlx`.
3.  **Optimisation par Snapshots** : Création d'instantanés de l'état des agrégats pour garantir des performances constantes.
4.  **Projections & Read Models** : Mise à jour de bases de données de lecture spécialisées dès qu'un changement survient.
5.  **Système de Plugins** : Architecture extensible pour injecter de la logique métier transverse.
6.  **Gestion de la Concurrence** : Utilise l'**Optimistic Concurrency Control** (système de versionnement).

### 🏢 Cas d'Usage
- **ERP** : Auditabilité native, consistance financière et évolutivité modulaire.
- **Fintech** : Gestion de portefeuilles et transactions.
- **Supply Chain** : Suivi du cycle de vie des produits et logistique.

Pour plus d'informations sur nos solutions, visitez [cdtfivem.com](https://cdtfivem.com) ou consultez notre page dédiée : [Oxide Solutions](https://cdtfivem.com/solutions/oxyde).

---

<a name="english"></a>
## 🇬🇧 English

**OxideLedger** is a modern and highly modular backend infrastructure framework, designed in **Rust**. It serves as a "Domain Engine" for critical systems such as **ERP**, **Fintech**, or any system requiring absolute data integrity.

### 🏗️ Technical Architecture
The project is structured into several crates (modules) to ensure loose coupling:

- **`oxide-core`** : The central engine managing Event Sourcing logic, storage, and state reconstruction.
- **`oxide-types`** : Definition of base types, aggregate contracts, and metadata.
- **`oxide-api`** : REST entry point (Axum) illustrating a concrete implementation for account management.

### 🚀 Key Features
1.  **Event Sourcing & CQRS** : Storage of the complete history of immutable facts (events). The current state is dynamically reconstructed.
2.  **Multi-Backend Event Store** : Support for In-Memory and PostgreSQL via `sqlx`.
3.  **Snapshot Optimization** : Creation of snapshots of aggregate states to ensure constant performance.
4.  **Projections & Read Models** : Updates specialized read databases as soon as a change occurs.
5.  **Plugin System** : Extensible architecture to inject cross-cutting business logic.
6.  **Concurrency Management** : Uses **Optimistic Concurrency Control** (versioning system).

### 🏢 Use Cases
- **ERP** : Native auditability, financial consistency, and modular scalability.
- **Fintech** : Portfolio and transaction management.
- **Supply Chain** : Product lifecycle tracking and logistics.

For more information about our solutions, visit [cdtfivem.com](https://cdtfivem.com) or check our dedicated page: [Oxide Solutions](https://cdtfivem.com/solutions/oxyde).

---

## 🛠️ Installation & Usage

```cmd
# Run the API
cargo run -p oxide-api
```

The API will be available at `http://localhost:3000`.
