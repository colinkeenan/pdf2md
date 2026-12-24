<!-- pdf2md:added -->
[← Lecture 21 Notes](24a-lecture-21-notes.md) · [Contents](00-contents.md) · [Lecture 22: transcript](25-lecture-22-quantum-electrodynamics.md) · [Lecture 23 Notes →](26a-lecture-23-notes.md)

---

# Lecture 22 Notes

<sup>Lecture 22 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=NfmgFECXqZY), the text between them is rewritten from the [transcript](25-lecture-22-quantum-electrodynamics.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-22-may-1-2023"></a>Lecture 22 (May 1, 2023)

_Quantum electrodynamics: coupling the Dirac field to the Maxwell field, the generalized gauge symmetry and the covariant derivative, gauge symmetry as a principle that determines interactions. Scalar QED: why the naive coupling fails, the quartic term. Feynman rules of QED and scalar QED, external photon legs. The cross section in non-relativistic quantum mechanics and the start of its relativistic generalization._

<a id="s-22-1"></a>

## 22.1 QED

<sup>[▶ 0:10](https://www.youtube.com/watch?v=NfmgFECXqZY&t=10s)</sup>

This lecture opens a new chapter of the course, _QED and elementary processes_. We have discussed the Maxwell action; with a source its Lagrangian density is

<a id="eq-22.1"></a>

```math
\mathcal{L}_{\text{Max}} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} - J^{\mu} A_{\mu} , \qquad J^{\mu} : \text{ conserved current} . \qquad \text{(22.1)}
```

Remember that $`J^{\mu}`$ has to be conserved, for the consistency of the Maxwell equations. The question is: what provides this $`J^{\mu}`$? Imagine that we introduce some other fields, for example a Dirac fermion, with the Lagrangian

<a id="eq-22.2"></a>

```math
\mathcal{L}_{\psi} = - i \bar{\psi} ( \gamma^{\mu} \partial_{\mu} - m ) \psi . \qquad \text{(22.2)}
```

As we discussed, the Dirac theory has a $`U(1)`$ global symmetry, and therefore a conserved Noether current:

<a id="eq-22.3"></a>

```math
\psi \to e^{i \alpha} \psi , \quad \alpha = \text{const} \qquad \Rightarrow \qquad J^{\mu} = \bar{\psi} \gamma^{\mu} \psi \quad ( \text{conserved} ) . \qquad \text{(22.3)}
```

If we want to couple the fermions to the Maxwell field, it is natural to identify the current in [(22.1)](#eq-22.1), which must be conserved, with this conserved current; that is why the same letter is used. This gives the Lagrangian of QED:

<a id="eq-22.4"></a>

```math
\mathcal{L}_{\text{QED}} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} - i \bar{\psi} ( \gamma^{\mu} \partial_{\mu} - m ) \psi - e \bar{\psi} \gamma^{\mu} \psi A_{\mu} . \qquad \text{(22.4)}
```

The first term is the free photon, the second the free fermion, and the last term couples them. It is cubic in the fields, so it is an interaction term. The constant $`e`$ plays a dual role:

1. it is a **coupling constant**, which determines the strength of the coupling between $`\psi`$ and $`A_{\mu}`$: the bigger $`e`$, the stronger the coupling;
2. it is the **unit of charge**. A conserved current can be multiplied by an arbitrary number and is still conserved; $`e`$ says in what unit the current $`\bar{\psi} \gamma^{\mu} \psi`$ is measured.

This $`e`$ is just the standard electric charge. If $`\psi`$ is the electron, $`e`$ is the electric charge of the electron, and [(22.4)](#eq-22.4) is the theory that governs the interaction between electrons and photons.

From the questions:

- In this framework $`e`$ can indeed be arbitrary, and different particles can have different charges: if we couple the photon to the muon as well, its charge $`\tilde{e}`$ need not be the same as $`e`$. In nature charge seems to be quantized, always a multiple of some unit. That is a highly unusual feature which cannot be explained in this framework; it has to be explained in another one, for example a grand unified theory.
- The Maxwell theory by itself has no fermion and the Dirac theory has no photon. [(22.4)](#eq-22.4) is a new theory in which we have added both and coupled them through $`J^{\mu} A_{\mu}`$, with $`J^{\mu}`$ the current of the fermion.

<a id="s-22-2"></a>

## 22.2 Gauge Invariance and the Covariant Derivative

<sup>[▶ 7:20](https://www.youtube.com/watch?v=NfmgFECXqZY&t=440s)</sup>

We can rewrite [(22.4)](#eq-22.4) in a slightly different way. The Maxwell part is unchanged, and the last two terms are combined:

<a id="eq-22.5"></a>

```math
\mathcal{L}_{\text{QED}} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} - i \bar{\psi} ( \gamma^{\mu} D_{\mu} - m ) \psi , \qquad D_{\mu} \psi = \partial_{\mu} \psi - i e A_{\mu} \psi . \qquad \text{(22.5)}
```

The $`\partial_{\mu} \psi`$ in $`D_{\mu} \psi`$ gives back the kinetic term, and the term $`- i e A_{\mu} \psi`$ gives $`- i \bar{\psi} \gamma^{\mu} ( - i e A_{\mu} ) \psi = - e \bar{\psi} \gamma^{\mu} \psi A_{\mu}`$. Mathematically the two forms are completely equivalent. But writing it this way makes a new property of the theory manifest.

We know that the Maxwell theory has a gauge symmetry, and that the Dirac theory has only a global symmetry: in [(22.3)](#eq-22.3) $`\alpha`$ must be a constant. When we combine them, the new Lagrangian has a **generalized gauge symmetry**. $`\mathcal{L}_{\text{QED}}`$ is invariant under

<a id="eq-22.6"></a>

```math
( * ) \qquad \begin{aligned} A_{\mu} &\to A_{\mu} + \partial_{\mu} \lambda ( x ) \equiv A_{\mu}' , \\ \psi ( x ) &\to e^{i e \lambda ( x )} \psi ( x ) \equiv \psi' ( x ) . \end{aligned} \qquad \text{(22.6)}
```

The function $`\lambda ( x )`$ is the same arbitrary function in both lines, so $`\psi`$ is now transformed by a _local_ phase, and the constant in the exponent is $`e`$. To see the invariance, define $`D_{\mu}'`$ by replacing $`A_{\mu}`$ by $`A_{\mu}'`$ in $`D_{\mu}`$. Then you can check that

<a id="eq-22.7"></a>

```math
D_{\mu}' \psi' = e^{i e \lambda ( x )} D_{\mu} \psi . \qquad \text{(22.7)}
```

When the derivative acts on $`\psi'`$ it also acts on the phase and gives an extra term with $`\partial_{\mu} \lambda`$; but $`A_{\mu}'`$ also contains an additional $`\partial_{\mu} \lambda`$, and the two extra terms cancel. So $`D_{\mu} \psi`$ transforms in a very simple way, with the same phase as $`\psi`$. And $`\bar{\psi}`$, which carries no derivative, simply transforms with $`e^{- i e \lambda ( x )}`$. Hence the phases cancel in [(22.5)](#eq-22.5): $`\mathcal{L}_{\text{QED}}`$ **is gauge invariant**.

This is a generalized gauge symmetry: besides $`A_{\mu}`$, the fermions are transformed too.

<a id="s-22-3"></a>

## 22.3 Gauge Symmetry Determines the Interactions

<sup>[▶ 13:22](https://www.youtube.com/watch?v=NfmgFECXqZY&t=802s)</sup>

Let us review the logic. We started with the Maxwell theory, which needs a current $`J^{\mu}`$ to be provided. The fermion theory has a conserved current, and we combined the two theories by using that current. It turned out that the combined theory has a generalized gauge symmetry, under which $`\psi`$ also transforms locally.

**We can also turn this around.** If we require the theory of $`A_{\mu}`$ and $`\psi`$ to be invariant under ( \* ), [(22.6)](#eq-22.6), this leads (perhaps not uniquely) to the interaction

<a id="eq-22.8"></a>

```math
( * ) \quad \Rightarrow \quad \text{interaction } e \bar{\psi} \gamma^{\mu} \psi A_{\mu} . \qquad \text{(22.8)}
```

That is, we want to couple $`A_{\mu}`$ and $`\psi`$; we know that $`A_{\mu}`$ already has a gauge symmetry; we generalize that gauge symmetry to include the fermions, and require the full theory to be invariant under it. This requirement forces the interaction to have the form [(22.8)](#eq-22.8). Even though this is only a rephrasing of what we just did, the rephrasing is powerful: by imposing a gauge symmetry we can deduce, or fix, the interactions: gauge symmetry $`\Longrightarrow`$ interactions.

This is in fact a **deep dynamical principle**: gauge (local) symmetries $`\Longleftrightarrow`$ interactions, and it applies to all interactions in nature. Here we see it for the electromagnetic interaction; the same thing happens for the weak interaction, for the strong interaction and for gravity. They can all be formulated as consequences of some local symmetries. Why nature works this way we do not really understand; it is just a fact that all our fundamental interactions can be understood like this.

From the questions:

- What motivates asserting the local symmetry? The Maxwell theory already has a gauge symmetry, and when we couple the fermion we want to generalize it. There is a natural generalization because the fermion is already invariant under the global phase symmetry; we only need to make it local.
- The gauge transformation of the wave function of a single particle in an electromagnetic field in quantum mechanics is the same as the one of $`\psi`$ here. There is a reason: in the non-relativistic limit this theory reduces to one-particle quantum mechanics, which should therefore have the same kind of symmetry.
- Gauge symmetries only tell us that some degrees of freedom are redundant, so it seems strange that they lead to something as physical as interactions. This is part of the mystery, and a long story. Roughly: the fundamental interactions in nature are all governed by massless particles, and such a massless particle cannot be described in a Lorentz-covariant way without such a redundancy.
- Could the Maxwell theory be quantized using $`\vec{E}`$ and $`\vec{B}`$ alone, without a gauge field? There is no good way to quantize it like that to give a nice quantum theory. Physically, too, $`A_{\mu}`$ plays a role: in the Aharonov–Bohm effect it matters even where $`\vec{E}`$ and $`\vec{B}`$ vanish. So $`A_{\mu}`$ is the more fundamental object, and $`\vec{E}`$ and $`\vec{B}`$ are derived from it.
- Extending the gauge symmetry to $`\psi`$ does not change the gauge fixing; what was done for the Maxwell field before is enough.

<a id="s-22-4"></a>

## 22.4 Scalar QED

<sup>[▶ 25:07](https://www.youtube.com/watch?v=NfmgFECXqZY&t=1507s)</sup>

A charged scalar field, i.e. a complex scalar, can also be coupled to the photon, as we did for the fermions. Consider a complex scalar, possibly with some interaction terms:

<a id="eq-22.9"></a>

```math
\mathcal{L}_{s} = - \partial_{\mu} \phi \, \partial^{\mu} \phi^{*} - m^{2} \phi^{*} \phi - V ( \phi \phi^{*} ) . \qquad \text{(22.9)}
```

It again has a $`U(1)`$ global symmetry, with the Noether current

<a id="eq-22.10"></a>

```math
\phi \to e^{i \alpha} \phi , \quad \alpha = \text{const} , \qquad J^{\mu} = - i \left( \partial^{\mu} \phi^{*} \, \phi - \partial^{\mu} \phi \, \phi^{*} \right) . \qquad \text{(22.10)}
```

**Naively**, we can try the same trick: combine this theory with the Maxwell theory and identify the current of [(22.1)](#eq-22.1) with [(22.10)](#eq-22.10). (Here $`F^{2}`$ is short for $`F_{\mu \nu} F^{\mu \nu}`$.) The tilde marks the naive theory:

<a id="eq-22.11"></a>

```math
\tilde{\mathcal{L}}_{\text{SQED}} = - \frac{1}{4} F^{2} + \mathcal{L}_{s} - e A_{\mu} J^{\mu} . \qquad \text{(22.11)}
```

This is the natural thing to do based on the fermion story. But one can easily check (do it yourself) that $`\tilde{\mathcal{L}}_{\text{SQED}}`$ is **not** gauge invariant: if we copy what we did for the fermion and take $`\phi ( x ) \to e^{i e \lambda ( x )} \phi ( x )`$, it is not invariant, and in fact no transformation of $`\phi`$ makes the whole thing invariant.

Why can't one simply leave $`\phi`$ unchanged? We said earlier that coupling $`A_{\mu}`$ to a conserved current gives a gauge-invariant theory. But [(22.10)](#eq-22.10) is conserved only when the equation of motion of the scalar theory is used, and once the scalar is coupled to $`A_{\mu}`$ its equation of motion changes. So the naive procedure is not guaranteed to work. In the fermion case it happened to work, because of the existence of the generalized symmetry.

This is bad. We need the gauge symmetry to get rid of the unphysical degrees of freedom in $`A_{\mu}`$: the photon should have only two polarizations, not four. If the gauge symmetry is broken by the coupling to the scalar, the theory cannot be consistent.

**The way out** is to generalize the principle and impose the gauge symmetry. We require the theory to be invariant under

<a id="eq-22.12"></a>

```math
A_{\mu} \to A_{\mu} + \partial_{\mu} \lambda , \qquad \phi \to e^{i e \lambda ( x )} \phi , \qquad \text{(22.12)}
```

> [!NOTE]
> **Note by Claude.** The board has $`\phi \to e^{- i e \lambda ( x )} \phi`$ here (and the transcript has "exponential minus ie lambda"). With $`D_{\mu} \phi = \partial_{\mu} \phi - i e A_{\mu} \phi`$ of [(22.13)](#eq-22.13) and $`A_{\mu} \to A_{\mu} + \partial_{\mu} \lambda`$, the extra terms cancel only for $`\phi \to e^{+ i e \lambda ( x )} \phi`$: $`D_{\mu}' ( e^{i e \lambda} \phi ) = e^{i e \lambda} ( \partial_{\mu} \phi + i e \partial_{\mu} \lambda \, \phi - i e A_{\mu} \phi - i e \partial_{\mu} \lambda \, \phi ) = e^{i e \lambda} D_{\mu} \phi`$. This is also the transformation of the fermion in [(22.6)](#eq-22.6) and the phase in [(22.14)](#eq-22.14), both as on the board.

To write down a theory invariant under this, we can borrow the insight from the fermionic case: there the derivative $`D_{\mu}`$ transforms nicely, and whether the field is a fermion or a boson, a spinor or a scalar, plays no role in that. So we introduce

<a id="eq-22.13"></a>

```math
D_{\mu} \phi = \partial_{\mu} \phi - i e A_{\mu} \phi , \qquad \text{(22.13)}
```

which transforms nicely:

<a id="eq-22.14"></a>

```math
D_{\mu}' \phi' \to e^{i e \lambda ( x )} D_{\mu} \phi . \qquad \text{(22.14)}
```

Then we can easily write down the Lagrangian: we replace the ordinary derivative by $`D_{\mu}`$,

<a id="eq-22.15"></a>

```math
\mathcal{L}_{\text{SQED}} = - \frac{1}{4} F^{2} - ( D_{\mu} \phi )^{*} ( D^{\mu} \phi ) - m^{2} \phi \phi^{*} - V ( \phi \phi^{*} ) , \qquad \text{(22.15)}
```

and this **is gauge invariant**. The terms $`m^{2} \phi \phi^{*}`$ and $`V ( \phi \phi^{*} )`$ do not involve derivatives, so the phases simply cancel in them.

$`D_{\mu}`$ is called the **covariant derivative**, because it transforms nicely (covariantly) under gauge transformations. It has a deep connection to mathematics: in differential geometry it is related to what is called a **connection**. We will not go into that.

Now compare [(22.15)](#eq-22.15) with the naive theory [(22.11)](#eq-22.11). The difference from the fermion case is that the fermion Lagrangian has only one derivative, while the scalar Lagrangian has two, and each derivative brings in an $`A_{\mu}`$. Expanding $`- ( D_{\mu} \phi )^{*} ( D^{\mu} \phi )`$ gives four terms; three of them are already in $`\tilde{\mathcal{L}}_{\text{SQED}}`$ (the kinetic term and the coupling $`- e A_{\mu} J^{\mu}`$), and one more is left over:

<a id="eq-22.16"></a>

```math
\mathcal{L}_{\text{SQED}} = \tilde{\mathcal{L}}_{\text{SQED}} - e^{2} A_{\mu} A^{\mu} \phi^{*} \phi . \qquad \text{(22.16)}
```

So there is a **quartic interaction** between $`A_{\mu}`$ and $`\phi`$. The coupling $`J^{\mu} A_{\mu}`$ alone gives only a cubic interaction, with two $`\phi`$'s and one $`A`$; because of the structure of $`D_{\mu}`$ we also get a term with two $`A`$'s and two $`\phi`$'s. With this term added, the whole theory is gauge invariant.

From the questions:

- One cannot add such a quartic term to the fermionic theory: by itself it is not gauge invariant. The fermion Lagrangian [(22.5)](#eq-22.5) is gauge invariant as it stands, because it has only one derivative, so its structure is simpler. In the scalar case the quartic term is required for gauge invariance.
- For both the fermion and the scalar one can write down more complicated terms that are gauge invariant; what we wrote down are just the simplest ones.

As before, the global charge of the scalar has now become the electric charge, which couples to the electromagnetic field.

<a id="s-22-5"></a>

## 22.5 Feynman Rules

<sup>[▶ 39:30](https://www.youtube.com/watch?v=NfmgFECXqZY&t=2370s)</sup>

**22.5.1 QED**

The propagators of $`A_{\mu}`$ and $`\psi`$ are the same as before: a propagator only cares about the quadratic part of the theory, not about the interactions. We draw a wavy line for the photon propagator and a solid line with an arrow for the fermion propagator. The interaction [(22.4)](#eq-22.4) gives a vertex with one fermion line coming in, one going out, and one photon; it is very similar to the Yukawa vertex we had before, with the scalar replaced by a photon. Its value is

<a id="eq-22.17"></a>

```math
- i e \gamma^{\mu} . \qquad \text{(22.17)}
```

The minus sign is the one in front of the interaction term in [(22.4)](#eq-22.4), the $`i`$ comes from the $`i`$ in $`e^{i S}`$, and the fields $`\bar{\psi}`$, $`\psi`$ and $`A_{\mu}`$ are taken care of by the lines, so only $`\gamma^{\mu}`$ is left. Pay attention: $`\gamma^{\mu}`$ is a matrix in spinor space, so one has to be careful in contracting the spinor indices.

![Figure 22.1](images/notes-lec22-fig1.svg)

_Figure 22.1: The Feynman rules of QED: the propagators of $`A_{\mu}`$ (wavy line) and $`\psi`$ (line with an arrow) are as before, and the vertex is $`- i e \gamma^{\mu}`$ (board at ▶ 53:45)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 53:45](images/notes-lec22-fig1.png)

</details>

**22.5.2 External Photon Legs**

<sup>[▶ 42:30](https://www.youtube.com/watch?v=NfmgFECXqZY&t=2550s)</sup>

For a Green function nothing new is needed: one just includes the external propagators. For a scattering amplitude, we mentioned before that for an external fermion we need to include its polarization spinor. Similarly, for an external photon we need to include its polarization vector. For an initial photon with momentum $`\vec{k}`$ and polarization $`\alpha`$, and for a final one (for a final state we normally draw the momentum arrow coming out), the external leg gives

<a id="eq-22.18"></a>

```math
\text{initial state } | \vec{k} , \alpha \rangle : \quad \varepsilon_{\mu}^{( \alpha )} ( k ) , \qquad \text{final state } \langle \vec{k} , \alpha | : \quad \left( \varepsilon_{\mu}^{( \alpha )} ( k ) \right)^{*} . \qquad \text{(22.18)}
```

![Figure 22.2](images/notes-lec22-fig2.svg)

_Figure 22.2: External photon legs in a scattering amplitude: an incoming photon of momentum $`k`$ and polarization $`\alpha`$ gives $`\varepsilon_{\mu}^{( \alpha )} ( k )`$, an outgoing one its complex conjugate (board at ▶ 45:00)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 45:00](images/notes-lec22-fig2.png)

</details>

<a id="s-22-5-3"></a>

**22.5.3 Scalar QED**

<sup>[▶ 44:50](https://www.youtube.com/watch?v=NfmgFECXqZY&t=2690s)</sup>

For scalar QED we introduce a dashed line for the scalar propagator. The arrow on it now has a meaning, since the scalar has a charge; it is not a momentum arrow that can be drawn either way. The coupling $`- e A_{\mu} J^{\mu}`$ gives a vertex with two scalar lines and one photon with index $`\mu`$; with momentum $`k`$ on the incoming scalar line and $`k'`$ on the outgoing one,

<a id="eq-22.19"></a>

```math
- i e ( k + k' )^{\mu} . \qquad \text{(22.19)}
```

The momenta appear because $`J^{\mu}`$ contains a derivative: the derivative acting on one $`\phi`$ gives $`k`$, the one acting on the other gives $`k'`$, and the vertex is the sum of the two terms. The quartic term of [(22.16)](#eq-22.16) gives a vertex with two scalar lines and two photons, with indices $`\mu`$ and $`\nu`$; since $`A_{\mu} A^{\mu}`$ is contracted, it contains $`\eta_{\mu \nu}`$:

<a id="eq-22.20"></a>

```math
- 2 i e^{2} \eta_{\mu \nu} . \qquad \text{(22.20)}
```

> [!NOTE]
> **Note by Claude.** The board and the lecture have $`- i e^{2} \eta_{\mu \nu}`$, without the factor $`2`$. The two photon lines of the vertex can be attached to the two identical fields $`A_{\mu}`$ and $`A^{\mu}`$ of $`- e^{2} A_{\mu} A^{\mu} \phi^{*} \phi`$ in two ways, which gives $`i \cdot ( - e^{2} ) \cdot 2 \eta_{\mu \nu}`$. This is the same counting that gives $`- i \lambda`$ in [(22.21)](#eq-22.21) from $`\tfrac{\lambda}{4} ( \phi \phi^{*} )^{2}`$: there the two $`\phi`$'s and the two $`\phi^{*}`$'s can each be attached in two ways, and $`2 \cdot 2 \cdot \tfrac{1}{4} = 1`$.

Depending on $`V`$, the scalar may have additional interactions. Suppose, for example, that

<a id="eq-22.21"></a>

```math
V ( \phi \phi^{*} ) = \frac{\lambda}{4} ( \phi \phi^{*} )^{2} \qquad \Rightarrow \qquad \text{four-scalar vertex: } - i \lambda , \qquad \text{(22.21)}
```

with two scalar lines coming in and two going out.

![Figure 22.3](images/notes-lec22-fig3.svg)

_Figure 22.3: The Feynman rules of scalar QED: the scalar propagator (dashed line with an arrow), the vertex $`- i e ( k + k' )^{\mu}`$ from $`A_{\mu} J^{\mu}`$, the vertex with two photons from the quartic term (on the board $`- i e^{2} \eta_{\mu \nu}`$, see the note above), and the vertex $`- i \lambda`$ for $`V = \tfrac{\lambda}{4} ( \phi \phi^{*} )^{2}`$ (board at ▶ 51:05)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 51:05](images/notes-lec22-fig3.png)

</details>

From the questions:

- For the fermions, the external legs and the rule for the order in which the matrices are multiplied (starting from one end of a fermion line) are exactly the same as before. The only new rules are for photons; one just has to be careful that some vertices are now matrices.
- The polarization vector of a physical photon is indeed transverse to its momentum. It can be chosen complex, for example for circular polarization; the ones we wrote down are real.
- For an internal photon one always uses the photon propagator, which includes everything; there is no sum over polarizations to be done by hand.
- The matrix $`\gamma^{\mu}`$ at the vertex is there because of the spinor nature of the fermion.
- The vertex with two scalars and one photon comes from $`A_{\mu} J^{\mu}`$, since $`J^{\mu}`$ contains two $`\phi`$'s.
- One cannot give the photon a mass by adding a term $`\propto A_{\mu} A^{\mu}`$ to the Lagrangian: it is not gauge invariant. That is why such a term was not added to the Maxwell theory, and it is ruled out here for the same reason; gauge symmetry is what ensures that the photon is massless. The photon can, however, gain a mass in another way, the **Higgs mechanism**: if $`\phi`$ has a vacuum expectation value, so that it has a constant part, the quartic term $`- e^{2} A_{\mu} A^{\mu} \phi^{*} \phi`$ of [(22.16)](#eq-22.16) becomes a mass term for the photon. This is precisely what happens inside every superconductor, where the photon is massive; it is responsible for the London and Meissner effects. In the superconductor it was understood by Philip Anderson, earlier; Higgs got the Nobel Prize because he predicted the particle. The same mechanism makes the carriers of the weak interaction massive: they start as massless particles, become massive through the Higgs mechanism, and so the weak interaction is short ranged.
- Scalar QED and fermion QED can be combined into one theory, with the electromagnetic field coupled to both charged scalars and charged fermions; they were separated here only for convenience. One can also add interactions directly between the fermions and the scalars, any one wants, as long as it is invariant under the gauge transformations.
- In the Standard Model the Higgs field is the only fundamental scalar; there are composite scalars, such as pions.

Asked which propagator to use for the photon, the lecturer wrote down the one from the end of last lecture, [(21.36)](24a-lecture-21-notes.md#eq-21.36). It depends on the parameter $`\xi`$; for $`\xi = 1`$ it is

<a id="eq-22.22"></a>

```math
\xi = 1 : \qquad \frac{- i \eta_{\mu \nu}}{k^{2} - i \epsilon} , \qquad \text{(22.22)}
```

and for $`\xi \neq 1`$ there are additional terms.

This concludes the discussion of QED. Next we want to study physical processes in QED. QED is real life, and to make connection with real experiments we need to develop one more thing: how to calculate a cross section.

<a id="s-22-6"></a>

## 22.6 Cross Section

<sup>[▶ 58:51](https://www.youtube.com/watch?v=NfmgFECXqZY&t=3531s)</sup>

This is a digression. First, let us recall how a cross section is defined in the scattering theory of non-relativistic quantum mechanics.

**22.6.1 Non-Relativistic Quantum Mechanics**

There is a target, normally taken to be a point. An incident beam of particles comes in along an axis, say the $`z`$-direction, interacts with the target and scatters. Around the target we put detectors to detect the scattered particles. A detector in the direction $`( \theta , \phi )`$ spans the solid angle $`d \Omega`$ as seen from the target.

![Figure 22.4](images/notes-lec22-fig4.svg)

_Figure 22.4: Scattering in non-relativistic quantum mechanics: an incident beam along $`z`$ hits the target; a detector in the direction $`( \theta , \phi )`$ spans the solid angle $`d \Omega`$ (board at ▶ 1:03:20)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:03:20](images/notes-lec22-fig4.png)

</details>

What we measure is

<a id="eq-22.23"></a>

```math
\left( \frac{d N}{d t} \right)_{\text{out}} ( \theta , \phi ) , \qquad \text{(22.23)}
```

the number of scattered particles per unit time registered by the detector at the location $`( \theta , \phi )`$. This depends on the interaction between the incident particle and the target, but also on many kinematic factors. Clearly it is proportional to the number of incident particles per unit time, and to the solid angle of the detector:

<a id="eq-22.24"></a>

```math
\left( \frac{d N}{d t} \right)_{\text{out}} \propto \left( \frac{d N}{d t} \right)_{\text{in}} d \Omega , \qquad \text{(22.24)}
```

where $`( d N / d t )_{\text{in}}`$ is the number of incident particles per unit time. Dividing by these obvious kinematic factors gives something more intrinsic to the interaction,

<a id="eq-22.25"></a>

```math
\frac{\left( \frac{d N}{d t \, d \Omega} \right)_{\text{out}}}{\left( \frac{d N}{d t} \right)_{\text{in}}} = \text{probability of a particle to be scattered to the } ( \theta , \phi ) \text{ direction} . \qquad \text{(22.25)}
```

This quantity captures the effect of the interaction, but it is not what is measured directly, since in an experiment it is not easy to count the incident particles. One always has a beam, with a large number of particles, and it is more convenient to use the **incident flux**, the number of particles per unit time and per unit area,

<a id="eq-22.26"></a>

```math
\left( \frac{d N}{d t \, d A} \right)_{\text{in}} , \qquad \text{(22.26)}
```

where $`A`$ is the cross section of the incident beam: we just need to know the density of the beam. Dividing by the flux instead defines the **differential cross section**

<a id="eq-22.27"></a>

```math
\frac{d \sigma}{d \Omega} = \frac{\left( \frac{d N}{d t \, d \Omega} \right)_{\text{out}}}{\left( \frac{d N}{d t \, d A} \right)_{\text{in}}} , \qquad \text{(22.27)}
```

which is what is actually measured. Two comments:

1. **It has the dimension of area**, since the ratio [(22.25)](#eq-22.25) is dimensionless and we have now also divided by an area.
2. **Physical meaning: the effective area of interaction.** Heuristically, imagine that the incident particle and the target have a short-range interaction and no longer interact beyond some distance. Then $`d \sigma / d \Omega`$ gives the area of interaction around the target for scattering into the direction $`( \theta , \phi )`$.

Integrating over all solid angles gives the **total cross section**,

<a id="eq-22.28"></a>

```math
\sigma_{\text{tot}} = \int \frac{d \sigma}{d \Omega} ( \theta , \phi ) \, d \Omega . \qquad \text{(22.28)}
```

The meaning of an effective area of interaction is seen in a very simple classical example; the definition is not quantum mechanical and can be used for any scattering, including in classical mechanics. For classical scattering of bullets off a billiard ball, a bullet that hits the ball changes direction and one that misses does not, so $`\sigma_{\text{tot}}`$ is the cross-section area of the billiard ball.

In quantum theory this is the heuristic way to understand $`\sigma`$: there is an effective cross-sectional area of the target, and outside it there is, heuristically, no interaction.

**22.6.2 Relativistic Generalization**

<sup>[▶ 1:12:50](https://www.youtube.com/watch?v=NfmgFECXqZY&t=4370s)</sup>

The discussion above is very specific: one particle scatters off another, and one particle comes out. In a relativistic theory the final state can contain two particles, or ten thousand, and this language no longer works. Still, one can define a cross section $`d \sigma_{\alpha \to \beta}`$ from an initial state $`\alpha`$ to a final state $`\beta`$.

1. We are interested in two initial particles, since experimentally it is convenient to scatter two particles; the final state can in principle be arbitrary:

   <a id="eq-22.29"></a>

   ```math
   1 + 2 \longrightarrow \beta . \qquad \text{(22.29)}
   ```

2. $`d \sigma_{\alpha \to \beta}`$ should be physically observable, essentially a measure of the probability of the scattering, so we require it to be **Lorentz invariant**. Moreover, in a relativistic scattering of two particles there is no notion of which one is the target and which the incident particle; the two play equal roles, so $`d \sigma_{\alpha \to \beta}`$ should be **symmetric under $`1 \leftrightarrow 2`$**.

3. We can always go to the rest frame of particle 2, and then we roughly have the non-relativistic situation: particle 1 comes in towards particle 2. There we can define the cross section based on the non-relativistic considerations. Since $`\beta`$ may contain many particles, a solid angle can no longer be defined, and we use instead the probability $`d P_{\alpha \to \beta}`$ to go from $`\alpha`$ to $`\beta`$, per unit time, divided by the incident flux of particle 1:

   <a id="eq-22.30"></a>

   ```math
   d \sigma_{\alpha \to \beta} = \frac{\left( \frac{d P_{\alpha \to \beta}}{d t} \right)}{\left( \frac{d N_{1}}{d t \, d A} \right)_{\text{in}}} \qquad ( \text{rest frame of } 2 ) . \qquad \text{(22.30)}
   ```

   Here $`N_{1}`$ is the number of particles of type 1.

Our strategy is to first calculate [(22.30)](#eq-22.30) in the rest frame of 2, and then construct its Lorentz-invariant version. This will be discussed next time.

---

[← Lecture 21 Notes](24a-lecture-21-notes.md) · [Contents](00-contents.md) · [Lecture 22: transcript](25-lecture-22-quantum-electrodynamics.md) · [Lecture 23 Notes →](26a-lecture-23-notes.md)
