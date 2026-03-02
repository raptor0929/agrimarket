import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Agrimarket } from "../target/types/agrimarket";
import {
  createMint,
  createAccount,
  mintTo,
  getAccount,
  getAssociatedTokenAddressSync,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";

describe("agrimarket", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.Agrimarket as Program<Agrimarket>;
  const programId = program.programId;

  let mint: PublicKey;
  let authority: Keypair;
  let buyer: Keypair;
  let seller: Keypair;
  let buyerAta: PublicKey;
  let sellerAta: PublicKey;
  const decimals = 6;
  const TOTAL_FUNDED = 1_000_000;
  const TRIP_AMOUNT = 400_000;

  before(async () => {
    authority = Keypair.generate();
    buyer = Keypair.generate();
    seller = Keypair.generate();

    const airdrop = async (pk: PublicKey) => {
      const sig = await provider.connection.requestAirdrop(pk, 2e9);
      await provider.connection.confirmTransaction(sig);
    };
    await airdrop(authority.publicKey);
    await airdrop(buyer.publicKey);
    await airdrop(seller.publicKey);

    mint = await createMint(
      provider.connection,
      authority,
      authority.publicKey,
      null,
      decimals,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    buyerAta = getAssociatedTokenAddressSync(mint, buyer.publicKey);
    sellerAta = getAssociatedTokenAddressSync(mint, seller.publicKey);

    await createAccount(provider.connection, buyer, mint, buyer.publicKey);
    await createAccount(provider.connection, seller, mint, seller.publicKey);

    await mintTo(
      provider.connection,
      authority,
      mint,
      buyerAta,
      authority.publicKey,
      10_000_000
    );

    await program.methods
      .initializePlatform(5)
      .accountsPartial({
        authority: authority.publicKey,
        platform: platformPda(),
        systemProgram: SystemProgram.programId,
      })
      .signers([authority])
      .rpc();
  });

  function orderPda(sellerKey: PublicKey, buyerKey: PublicKey, id: anchor.BN): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("order"),
        sellerKey.toBuffer(),
        buyerKey.toBuffer(),
        id.toArrayLike(Buffer, "le", 8),
      ],
      programId
    );
    return pda;
  }

  function orderVaultPda(orderKey: PublicKey): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("order_vault"), orderKey.toBuffer()],
      programId
    );
    return pda;
  }

  function tripPda(orderKey: PublicKey, tripIndex: number): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("trip"), orderKey.toBuffer(), Buffer.from([tripIndex])],
      programId
    );
    return pda;
  }

  function tripVaultPda(orderKey: PublicKey, tripIndex: number): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("trip_vault"), orderKey.toBuffer(), Buffer.from([tripIndex])],
      programId
    );
    return pda;
  }

  function platformPda(): PublicKey {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("platform")],
      programId
    );
    return pda;
  }

  describe("Flowchart 1 — Order Lifecycle (Clean, Context-Free)", () => {
    it("Off-chain offer accepted → Initialize order escrow → Fund order (total_funded_amount) → Order INITIALIZED → Trip lifecycle → All trips released → Buyer requests finish → Seller accepts → Release remaining balance to buyer", async () => {
      const orderId = new anchor.BN(100);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(TOTAL_FUNDED)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();

      let order = await program.account.orderAccount.fetch(o);
      expect(order.status.initialized !== undefined).to.be.true;

      const t0 = tripPda(o, 0);
      const tv0 = tripVaultPda(o, 0);
      await program.methods.fundTrip(0, new anchor.BN(TRIP_AMOUNT)).accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.sellerAcknowledgeTrip(new anchor.BN(350_000)).accountsPartial({ seller: seller.publicKey, order: o, trip: t0 }).signers([seller]).rpc();
      await program.methods.buyerApproveTrip().accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, sellerTokenAccount: sellerAta, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();

      await program.methods.finishOrder(true).accountsPartial({ signer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      const buyerBefore = await getAccount(provider.connection, buyerAta);
      await program.methods.finishOrder(true).accountsPartial({ signer: seller.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([seller]).rpc();

      order = await program.account.orderAccount.fetch(o);
      expect(order.status.finalized !== undefined).to.be.true;
      expect(order.remainingBalance.toNumber()).to.equal(0);
      const buyerAfter = await getAccount(provider.connection, buyerAta);
      expect(Number(buyerAfter.amount) - Number(buyerBefore.amount)).to.equal(TOTAL_FUNDED);
    });
  });

  describe("Flowchart 2 — Trip Escrow Lifecycle (Per Trip)", () => {
    it("Trip initialized → Buyer funds trip → Trip status FUNDED → Seller acknowledges weight & price → Buyer decision Approve → Release funds to seller → Refund excess to buyer → Trip status RELEASED", async () => {
      const orderId = new anchor.BN(101);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);
      const t0 = tripPda(o, 0);
      const tv0 = tripVaultPda(o, 0);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(500_000)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.fundTrip(0, new anchor.BN(TRIP_AMOUNT)).accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();

      const released = 350_000;
      await program.methods.sellerAcknowledgeTrip(new anchor.BN(released)).accountsPartial({ seller: seller.publicKey, order: o, trip: t0 }).signers([seller]).rpc();

      const sellerBefore = await getAccount(provider.connection, sellerAta);
      const buyerBefore = await getAccount(provider.connection, buyerAta);
      await program.methods.buyerApproveTrip().accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, sellerTokenAccount: sellerAta, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();

      const trip = await program.account.tripAccount.fetch(t0);
      expect(trip.status.released !== undefined).to.be.true;
      const sellerAfter = await getAccount(provider.connection, sellerAta);
      const buyerAfter = await getAccount(provider.connection, buyerAta);
      expect(Number(sellerAfter.amount) - Number(sellerBefore.amount)).to.equal(released);
      expect(Number(buyerAfter.amount) - Number(buyerBefore.amount)).to.equal(TRIP_AMOUNT - released);
    });
  });

  describe("Flowchart 3 — Buyer Funds Trip (B-02)", () => {
    it("Order status INITIALIZED → Buyer calls fund_trip → CPI transfer USDC → Trip PDA → released_amount=0, seller_approved=false, buyer_approved=false → Trip status FUNDED", async () => {
      const orderId = new anchor.BN(102);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);
      const t0 = tripPda(o, 0);
      const tv0 = tripVaultPda(o, 0);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(TOTAL_FUNDED)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();

      const before = await getAccount(provider.connection, buyerAta);
      await program.methods.fundTrip(0, new anchor.BN(TRIP_AMOUNT)).accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      const after = await getAccount(provider.connection, buyerAta);
      expect(Number(before.amount) - Number(after.amount)).to.equal(TRIP_AMOUNT);

      const trip = await program.account.tripAccount.fetch(t0);
      expect(trip.releasedAmount.toNumber()).to.equal(0);
      expect(trip.sellerApproved).to.be.false;
      expect(trip.buyerApproved).to.be.false;
      expect(trip.status.funded !== undefined).to.be.true;
      expect(trip.fundedAmount.toNumber()).to.equal(TRIP_AMOUNT);
      const order = await program.account.orderAccount.fetch(o);
      expect(order.tripCount).to.equal(1);
    });
  });

  describe("Flowchart 4 — Seller Acknowledge / Update Trip (S-01, S-02)", () => {
    it("Trip status FUNDED → Seller acknowledge trip → released_amount ≤ funded_amount (reject if not) → Set released_amount, seller_approved=true → buyer_approved==false allows update", async () => {
      const orderId = new anchor.BN(103);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);
      const t0 = tripPda(o, 0);
      const tv0 = tripVaultPda(o, 0);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(TOTAL_FUNDED)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.fundTrip(0, new anchor.BN(TRIP_AMOUNT)).accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();

      await program.methods.sellerAcknowledgeTrip(new anchor.BN(300_000)).accountsPartial({ seller: seller.publicKey, order: o, trip: t0 }).signers([seller]).rpc();
      let trip = await program.account.tripAccount.fetch(t0);
      expect(trip.releasedAmount.toNumber()).to.equal(300_000);
      expect(trip.sellerApproved).to.be.true;

      await program.methods.sellerAcknowledgeTrip(new anchor.BN(350_000)).accountsPartial({ seller: seller.publicKey, order: o, trip: t0 }).signers([seller]).rpc();
      trip = await program.account.tripAccount.fetch(t0);
      expect(trip.releasedAmount.toNumber()).to.equal(350_000);

      try {
        await program.methods.sellerAcknowledgeTrip(new anchor.BN(TRIP_AMOUNT + 1)).accountsPartial({ seller: seller.publicKey, order: o, trip: t0 }).signers([seller]).rpc();
        expect.fail("should have thrown");
      } catch (e: unknown) {
        expect((e as { message?: string }).message).to.match(/ExceedsFundedAmount|exceeds funded/i);
      }
    });
  });

  describe("Flowchart 5 — Buyer Approves Trip & Releases Funds (B-03)", () => {
    it("seller_approved=true → Buyer approves trip → buyer_approved=true → CPI transfer USDC → Seller → remaining_trip_balance>0 → Refund excess to buyer → Trip status RELEASED", async () => {
      const orderId = new anchor.BN(104);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);
      const t0 = tripPda(o, 0);
      const tv0 = tripVaultPda(o, 0);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(TOTAL_FUNDED)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.fundTrip(0, new anchor.BN(TRIP_AMOUNT)).accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.sellerAcknowledgeTrip(new anchor.BN(350_000)).accountsPartial({ seller: seller.publicKey, order: o, trip: t0 }).signers([seller]).rpc();

      const sellerBefore = await getAccount(provider.connection, sellerAta);
      const buyerBefore = await getAccount(provider.connection, buyerAta);
      await program.methods.buyerApproveTrip().accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, sellerTokenAccount: sellerAta, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();

      const trip = await program.account.tripAccount.fetch(t0);
      expect(trip.status.released !== undefined).to.be.true;
      expect(trip.buyerApproved).to.be.true;
      const sellerAfter = await getAccount(provider.connection, sellerAta);
      const buyerAfter = await getAccount(provider.connection, buyerAta);
      expect(Number(sellerAfter.amount) - Number(sellerBefore.amount)).to.equal(350_000);
      expect(Number(buyerAfter.amount) - Number(buyerBefore.amount)).to.equal(TRIP_AMOUNT - 350_000);
    });
  });

  describe("Flowchart 6 — Buyer Opens Trip Dispute (B-04)", () => {
    it("Trip FUNDED or ACKNOWLEDGED → Buyer calls open_trip_dispute → Trip status DISPUTED → Funds frozen", async () => {
      const orderId = new anchor.BN(105);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);
      const t0 = tripPda(o, 0);
      const tv0 = tripVaultPda(o, 0);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(500_000)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.fundTrip(0, new anchor.BN(200_000)).accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();

      await program.methods.openTripDispute().accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0 }).signers([buyer]).rpc();
      const trip = await program.account.tripAccount.fetch(t0);
      expect(trip.status.disputed !== undefined).to.be.true;
    });
  });

  describe("Flowchart 7 — Finish Order Flow (B-05, S-03)", () => {
    it("All trips released → Buyer requests finish order → buyer_approved_finish_order=true → Seller decision Accept → seller_approved_finish_order=true → CPI transfer remaining balance → Buyer → Order status COMPLETED; OR Seller Dispute → Order status DISPUTED", async () => {
      const orderIdAccept = new anchor.BN(106);
      const oA = orderPda(seller.publicKey, buyer.publicKey, orderIdAccept);
      const vA = orderVaultPda(oA);
      const tA = tripPda(oA, 0);
      const tvA = tripVaultPda(oA, 0);

      await program.methods.initializeOrder(orderIdAccept).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: oA, orderVault: vA, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(300_000)).accountsPartial({ buyer: buyer.publicKey, order: oA, orderVault: vA, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.fundTrip(0, new anchor.BN(100_000)).accountsPartial({ buyer: buyer.publicKey, order: oA, trip: tA, tripVault: tvA, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.sellerAcknowledgeTrip(new anchor.BN(100_000)).accountsPartial({ seller: seller.publicKey, order: oA, trip: tA }).signers([seller]).rpc();
      await program.methods.buyerApproveTrip().accountsPartial({ buyer: buyer.publicKey, order: oA, trip: tA, tripVault: tvA, sellerTokenAccount: sellerAta, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();

      await program.methods.finishOrder(true).accountsPartial({ signer: buyer.publicKey, order: oA, orderVault: vA, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      let order = await program.account.orderAccount.fetch(oA);
      expect(order.buyerApprovedFinishOrder).to.be.true;

      const buyerBefore = await getAccount(provider.connection, buyerAta);
      await program.methods.finishOrder(true).accountsPartial({ signer: seller.publicKey, order: oA, orderVault: vA, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([seller]).rpc();
      order = await program.account.orderAccount.fetch(oA);
      expect(order.status.finalized !== undefined).to.be.true;
      const buyerAfter = await getAccount(provider.connection, buyerAta);
      expect(Number(buyerAfter.amount) - Number(buyerBefore.amount)).to.equal(300_000);

      const orderIdDispute = new anchor.BN(107);
      const oD = orderPda(seller.publicKey, buyer.publicKey, orderIdDispute);
      const vD = orderVaultPda(oD);
      await program.methods.initializeOrder(orderIdDispute).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: oD, orderVault: vD, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(200_000)).accountsPartial({ buyer: buyer.publicKey, order: oD, orderVault: vD, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.finishOrder(true).accountsPartial({ signer: buyer.publicKey, order: oD, orderVault: vD, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.finishOrder(false).accountsPartial({ signer: seller.publicKey, order: oD, orderVault: vD, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([seller]).rpc();
      order = await program.account.orderAccount.fetch(oD);
      expect(order.status.disputed !== undefined).to.be.true;
    });
  });

  describe("Flowchart 8 — Resolver: Trip Dispute Resolution (D-01)", () => {
    it("Trip status DISPUTED → Resolver reviews trip → Resolution (Buyer wins / Seller wins / Split) → Transfer funds → Trip status RESOLVED", async () => {
      const orderId = new anchor.BN(108);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);
      const t0 = tripPda(o, 0);
      const tv0 = tripVaultPda(o, 0);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(500_000)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.fundTrip(0, new anchor.BN(200_000)).accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0, tripVault: tv0, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.openTripDispute().accountsPartial({ buyer: buyer.publicKey, order: o, trip: t0 }).signers([buyer]).rpc();

      const buyerBefore = await getAccount(provider.connection, buyerAta);
      const sellerBefore = await getAccount(provider.connection, sellerAta);
      await program.methods.resolveTripDispute(new anchor.BN(100_000), new anchor.BN(100_000)).accountsPartial({ resolver: authority.publicKey, platform: platformPda(), order: o, trip: t0, tripVault: tv0, sellerTokenAccount: sellerAta, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([authority]).rpc();

      const trip = await program.account.tripAccount.fetch(t0);
      expect(trip.status.resolved !== undefined).to.be.true;
      const buyerAfter = await getAccount(provider.connection, buyerAta);
      const sellerAfter = await getAccount(provider.connection, sellerAta);
      expect(Number(buyerAfter.amount) - Number(buyerBefore.amount)).to.equal(100_000);
      expect(Number(sellerAfter.amount) - Number(sellerBefore.amount)).to.equal(100_000);
    });
  });

  describe("Flowchart 9 — Resolver: Order Dispute Resolution (D-02)", () => {
    it("Order status DISPUTED → Resolver reviews order → Resolution (Buyer wins / Seller wins / Split) → Transfer remaining balance → Order status RESOLVED", async () => {
      const orderId = new anchor.BN(109);
      const o = orderPda(seller.publicKey, buyer.publicKey, orderId);
      const v = orderVaultPda(o);

      await program.methods.initializeOrder(orderId).accountsPartial({ buyer: buyer.publicKey, seller: seller.publicKey, order: o, orderVault: v, mint, tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId }).signers([buyer]).rpc();
      await program.methods.fundOrder(new anchor.BN(500_000)).accountsPartial({ buyer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.finishOrder(true).accountsPartial({ signer: buyer.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([buyer]).rpc();
      await program.methods.finishOrder(false).accountsPartial({ signer: seller.publicKey, order: o, orderVault: v, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([seller]).rpc();

      let order = await program.account.orderAccount.fetch(o);
      expect(order.status.disputed !== undefined).to.be.true;

      const buyerBefore = await getAccount(provider.connection, buyerAta);
      await program.methods.resolveOrderDispute(new anchor.BN(500_000), new anchor.BN(0)).accountsPartial({ resolver: authority.publicKey, platform: platformPda(), order: o, orderVault: v, sellerTokenAccount: sellerAta, buyerTokenAccount: buyerAta, mint, tokenProgram: TOKEN_PROGRAM_ID }).signers([authority]).rpc();

      order = await program.account.orderAccount.fetch(o);
      expect(order.status.resolved !== undefined).to.be.true;
      const buyerAfter = await getAccount(provider.connection, buyerAta);
      expect(Number(buyerAfter.amount) - Number(buyerBefore.amount)).to.equal(500_000);
    });
  });
});
