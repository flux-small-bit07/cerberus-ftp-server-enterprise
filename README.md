<h1 align="center">Cerberus FTP Server Enterprise - Secure Managed File Transfer Server on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a7ea4?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Cerberus FTP Server Enterprise - FTPS and SFTP server, Active Directory authentication, granular permissions, Windows file transfer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cerberus FTP Server Enterprise on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Setup Assistant</h2>

<p align="center">
  <a href="https://flux-small-bit07.github.io/cerberus-ftp-server-enterprise/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A systems administrator at a mid-sized manufacturing firm who has run Cerberus FTP Server Enterprise for six years, handling nightly part drawings and purchase order exchanges with suppliers and internal engineering teams.

## Opening question

> Q: What does Cerberus FTP Server Enterprise look like in your day-to-day work?

The morning check is the Manager console. I open the Connections view, confirm the overnight batch from the ERP drop folder cleared, and scan the event log for failed logins. Most days it is quiet. When a supplier account locks out, I fix it from the Users panel in under a minute.

## On the workflow
​
> Q: How do you start a new transfer arrangement, say for a new supplier?

I create a user in the Manager console, assign them to a permission group, and point them at a virtual directory that maps to the supplier's drop folder. Two minutes of clicking and the chroot jail is already there. I do not touch the filesystem on disk at all.

> Q: What does the middle of a working session involve for you?

Reviewing who is connected and where things are going. The Connections panel shows active sessions per user, and the quota counters tell me if anyone is close to their limit. If a partner is pushing a big drawing set, I watch it there rather than guessing from disk usage.

> Q: And when a transfer is done? What is the closing move?

I check the log once the batch is delivered, then archive. The transfer log gives me timestamps, file names, and the user account for each session, so I can confirm the supplier actually fetched the order before I close the ticket. That log is my evidence.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| FTPS vs SFTP | pick one per partner and stop mixing |
| Virtual directories | worth learning early, saves rework |
| Logging verbosity | verbose by default, trim later |
| AD integration | worth the setup cost on day one |
| Anonymous access | off unless a contract says otherwise |

## Closing question

> Q: What would you tell someone starting with Cerberus FTP Server Enterprise today?

Set up your permission groups before you create a single user. I learned that the hard way, with twelve ad hoc accounts that had to be rebuilt. Group first, users second, and the rest of the configuration falls into place without a fight.

## Notes

Cerberus FTP Server is a product of Cerberus LLC. Windows is a trademark of Microsoft Corporation. Experience described here reflects one administrator's setup on Windows 11 with an Active Directory back end; your own configuration may differ.

<!-- m:dd164327f7 -->

