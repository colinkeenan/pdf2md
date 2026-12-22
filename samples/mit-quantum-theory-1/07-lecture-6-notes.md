[← Lecture 5 Notes](06-lecture-5-notes.md) · [Contents](00-contents.md) · [Lecture 7 Notes →](08-lecture-7-notes.md)

---

# Lecture 6 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p33" href="pdf/MIT8_321F17_lec6.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 33]</sup></a> <sup>Lecture 6 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-6-sep-25-2017"></a>Lecture 6 (Sep. 25, 2017)

<a id="01-6-1-solving-problems-in-convenient-bases"></a>

## 6.1 Solving Problems in Convenient Bases

Last time we talked about the momentum and position bases. From a practical point of view, it often pays off to not solve a particular problem in the position basis, and instead choose a more convenient basis, such as the momentum basis. Suppose we have a Hamiltonian

<a id="eq-6.1"></a>

```math
H = - \frac{1}{2 m} \frac{d^{2}}{d x^{2}} + ax. \qquad \text{(6.1)}
```

We could solve this in the position basis; it is a second-order differential equation, with solutions called Airy functions. However, this is easy to solve in the momentum basis. In the momentum basis, the Hamiltonian becomes

<a id="eq-6.2"></a>

```math
H = \frac{p^{2}}{2 m} + ia \hbar \frac{d}{d p} , \qquad \text{(6.2)}
```

which is only a first-order differential equation.

<!-- pdf2md:indent -->
For other problems, the most convenient basis may not be the position or the momentum basis, but rather some mixed basis. It is worth becoming comfortable with change of basis in order to simplify problems.

<a id="02-6-2-quantum-dynamics"></a>

## 6.2 Quantum Dynamics

Recall the fourth postulate: time evolution is a map

<a id="eq-6.3"></a>

```math
| \psi ( t ) \rangle \mapsto \left| \psi \left( t^{\prime} \right) \right\rangle = U \left( t^{\prime} ,t \right) | \psi ( t ) \rangle , \qquad \text{(6.3)}
```

where $`U ( t^{\prime} ,t )`$ is the time-evolution operator, which is unitary. In the case where $`t^{\prime}`$ and $`t`$ differ by an infinitesimal amount, we can rewrite time evolution as a differential equation,

<a id="eq-6.4"></a>

```math
i \hbar \frac{d}{d t} | \psi ( t ) \rangle = H ( t ) | \psi ( t ) \rangle , \qquad \text{(6.4)}
```

where $`H ( t )`$ is the Hamiltonian, which is a Hermitian operator.

<!-- pdf2md:indent -->
In general, we can always write

<a id="eq-6.5"></a>

```math
\left| \psi \left( t^{\prime} \right) \right\rangle = U \left( t^{\prime} ,t \right) | \psi ( t ) \rangle \qquad \text{(6.5)}
```

for _some_ operator $`U ( t^{\prime} ,t )`$. What statements can we make about the operator $`U ( t^{\prime} ,t )`$? We can say the following:

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">1. </span>The probability must be conserved. We start with a state for which the total probability of all outcomes of a measurement is 1, and so we expect that after evolving in time, we should arrive at a state that also has total probability 1. This implies that $`U`$ must be unitary, which we will now prove.

<a id="proof-1"></a>_Proof._ Let us expand the state $`| \psi ( t ) \rangle`$ as

<a id="eq-6.6"></a>

```math
| \psi ( t ) \rangle = \sum_{n} c_{n} ( t ) | a_{n} \rangle , \qquad \text{(6.6)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec6.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 33]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p34" href="pdf/MIT8_321F17_lec6.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 34]</sup></a> <sup>Lecture 6 8.321 Quantum Theory I, Fall 2017</sup>

with $`\{| a_{n} \rangle \}`$ a basis of eigenstates of any observable $`A`$. The probability of a measurement of $`A`$ yielding the result $`a_{n}`$ at time $`t`$ is given by

<a id="eq-6.7"></a>

```math
\text{ Prob } ( A = a_{n} \text{ at time } t ) : = p ( a_{n} ; t ) = | c_{n} ( t ) |^{2} , \qquad \text{(6.7)}
```

where we have introduced the shorthand notation $`p ( a_{n} ; t )`$ for this probability. The total probability must be 1,

<a id="eq-6.8"></a>

```math
\sum_{n} p ( a_{n} ; t ) = 1 , \qquad \text{(6.8)}
```

which is simply the statement that the state $`| \psi ( t ) \rangle`$ must be normalized,

<a id="eq-6.9"></a>

```math
\sum_{n} | c_{n} ( t ) |^{2} = 1 . \qquad \text{(6.9)}
```

```math
\text{ At a later time } t^{\prime} , \text{ we have }
```

<a id="eq-6.10"></a>

```math
p \left( a_{n} ; t^{\prime} \right) = \left| c_{n} \left( t^{\prime} \right) \right|^{2} , \qquad \text{(6.10)}
```

and once again, requiring that the total probability be 1 requires that $`| \psi ( t^{\prime} ) \rangle`$ be normalized,

<a id="eq-6.11"></a>

```math
\sum_{n} \left| c_{n} \left( t^{\prime} \right) \right|^{2} = 1 . \qquad \text{(6.11)}
```

Thus, we must have

<a id="eq-6.12"></a>

```math
\langle \psi(t') | \psi(t') \rangle = \langle \psi(t) | U^{\dagger}(t',t) U(t',t) | \psi(t) \rangle = 1 \qquad \text{(6.12)}
```

for arbitrary normalized $`| \psi ( t ) \rangle`$. This is satisfied if and only if $`U^{\dagger} ( t^{\prime} ,t ) U ( t^{\prime} ,t ) = 𝟙`$, i.e., if $`U`$ is unitary.

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">2. </span>We demand that the time-evolution operator satisfy composition, i.e.,

<a id="eq-6.13"></a>

```math
U ( t_{f} ,t_{i} ) = U ( t_{f} ,t ) U ( t,t_{i} ) \qquad \text{(6.13)}
```

for all $`t_{i} <t<t_{f}`$.

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">3. </span>We require that

<a id="eq-6.14"></a>

```math
U ( t,t ) = 𝟙 . \qquad \text{(6.14)}
```

</div>

We will now build up an arbitrary time-evolution operator as a sequence of infinitesimal time-evolution operators. Consider a time evolution $`U ( t + \ \text{d} t,t )`$; we can expand this as a power series in the infinitesimal d$`t`$, yielding

<a id="eq-6.15"></a>

```math
U ( t + d t,t ) = 𝟙 - \frac{i}{\hbar} H d t + O \left( ( d t )^{2} \right) \qquad \text{(6.15)}
```

for some operator $`H`$ (which we do not yet know anything about).The factors of $`i`$ and $`\hbar`$ are put in for historical reasons, but note that we can always expand $`U ( t + \ \text{d} t,t )`$ in this way. We will neglect higher-order terms because d$`t`$ is infinitesimal. We then have

<a id="eq-6.16"></a>

```math
U^{\dagger} ( t + d t,t ) = 𝟙 + \frac{i}{\hbar} H^{\dagger} d t + O \left( ( d t )^{2} \right) . \qquad \text{(6.16)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec6.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 34]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p35" href="pdf/MIT8_321F17_lec6.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 35]</sup></a> <sup>Lecture 6 8.321 Quantum Theory I, Fall 2017</sup>

Requiring unitarity, $`U^{\dagger} U = 𝟙`$, then gives us

<a id="eq-6.17"></a>

```math
U^{\dagger} U = \left( 𝟙 - \frac{i}{\hbar} H d t + \cdots \right) \left( 𝟙 + \frac{i}{\hbar} H^{\dagger} d t + \cdots \right) = 𝟙 + \frac{i}{\hbar} \left( H^{\dagger} - H \right) d t + O \left( ( d t )^{2} \right) = 𝟙 . \qquad \text{(6.17)}
```

We conclude that we must have $`H^{\dagger} = H`$, i.e., $`H`$ must be Hermitian. The statement that $`U`$ is a unitary operator is equivalent to the statement that $`H`$ is Hermitian. We will call $`H`$ the _Hamiltonian_. Shortly, we will make the connection between this operator and the Hamiltonian we know from classical physics.

<!-- pdf2md:indent -->
Applying the infinitesimal time-evolution operator to a state, we find

<a id="eq-6.18"></a>

```math
| \psi ( t + d t,t ) \rangle = \left( 𝟙 - \frac{i}{\hbar} H d t + O \left( ( d t )^{2} \right) \right) | \psi ( t ) \rangle . \qquad \text{(6.18)}
```

We can write this statement as

<a id="eq-6.19"></a>

```math
i \hbar \frac{d}{d t} | \psi ( t ) \rangle = H | \psi ( t ) \rangle , \qquad \text{(6.19)}
```

which we recognize as the Schrödinger equation.

<!-- pdf2md:indent -->
Now let’s connect this to the discussion of unitary spatial translations. We can think of time evolution as translation in time. At the end of the last lecture, we alluded to the fact that an infinitesimal spatial translation is generated by the Hermitian momentum operator. This is exactly analogous to the statement that infinitesimal time evolutions are generated by the Hamiltonian, which is Hermitian. (Note that momentum is the conserved Noether charge associated to spatial translations, and energy is the conserved Noether charge associated to time translations.)

**6.2.1 Brief Aside on Classical Mechanics**

In classical mechanics, time evolution is dictated by Newton’s laws. Over the centuries, Newton’s laws have been massaged into various forms. Classically, the state of a particle is specified by its position $`q ( t )`$ and momentum $`p ( t )`$. Given such a state, how do $`q ( t ) ,p ( t )`$ change as a function of time? This is described by the equations of motion for the particle, which are known as Hamilton’s equations:

<a id="eq-6.20"></a>

```math
\frac{d q}{d t} = \frac{\partial H}{\partial p} , \quad \frac{d p}{d t} = - \frac{\partial H}{\partial q} , \qquad \text{(6.20)}
```

where $`H = H ( q,p )`$ is the classical Hamiltonian.

<!-- pdf2md:indent -->
As an example, consider

<a id="eq-6.21"></a>

```math
H ( q,p ) = \frac{p^{2}}{2 m} + V ( q ) . \qquad \text{(6.21)}
```

Hamilton’s equations then give

<a id="eq-6.22"></a>

```math
\dot{q} = \frac{p}{m} , \quad \dot{p} = -\nabla_{q} V, \qquad \text{(6.22)}
```

which are simply Newton’s equations of motion.

<!-- pdf2md:indent -->
The space of $`( q,p )`$ is known as _phase space_. The classical time evolution given by Hamilton’s equation is such that the area of a region of phase space is preserved by the time evolution (Liouville’s theorem). Suppose we have a collection of particles, each with different values of $`q,p`$. This collection fills out a region in phase space. If we evolve each particle in time, the shape of the region in phase space will change, but its area will be conserved.

<!-- pdf2md:indent -->
We can state Liouville’s theorem formally in terms of the Poisson bracket, defined as

<a id="eq-6.23"></a>

```math
\{ f,g \} = \frac{\partial f}{\partial q} \frac{\partial g}{\partial p} - \frac{\partial g}{\partial q} \frac{\partial f}{\partial p} . \qquad \text{(6.23)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec6.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 35]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p36" href="pdf/MIT8_321F17_lec6.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 36]</sup></a> <sup>Lecture 6 8.321 Quantum Theory I, Fall 2017</sup>

Any observable $`A`$ (that only depends on time through $`q`$ and $`p`$) evolves in time according to

<a id="eq-6.24"></a>

```math
\frac{d A}{d t} = \{ A,H \} . \qquad \text{(6.24)}
```

In particular, taking $`A = q`$ yields

<a id="eq-6.25"></a>

```math
\frac{d q}{d t} = \{ q,H \} = \frac{\partial H}{\partial p} \qquad \text{(6.25)}
```

and taking $`A = p`$ yields

<a id="eq-6.26"></a>

```math
\frac{d p}{d t} = \{ p,H \} = - \frac{\partial H}{\partial q} . \qquad \text{(6.26)}
```

<!-- pdf2md:indent -->
Classically, the Hamiltonian is (usually) the total energy of the system. In quantum mechanics, we refer to $`H`$ as the Hamiltonian because it is the operator that returns the energy of the system. In quantum mechanics, the Hamiltonian (energy) operator and the time operator are more deeply related because of the time-energy uncertainty relation.

**6.2.2 The Heisenberg Picture**

Let’s start with the Schrödinger equation

<a id="eq-6.27"></a>

```math
i \hbar \frac{d}{d t} | \psi ( t ) \rangle = H | \psi ( t ) \rangle . \qquad \text{(6.27)}
```

For a closed system, $`H`$ is independent of time, and we can solve this equation exactly, in some formal sense, as

<a id="eq-6.28"></a>

```math
| \psi ( t ) \rangle = e^{- iHt/ \hbar} | \psi ( 0 ) \rangle . \qquad \text{(6.28)}
```

Thus, the time-evolution operator is given by

<a id="eq-6.29"></a>

```math
U ( t, 0 ) = e^{- iHt/ \hbar} . \qquad \text{(6.29)}
```

<!-- pdf2md:indent -->
The physically significant quantities are matrix elements of operators,

<a id="eq-6.30"></a>

```math
\left\langle \psi^{\prime} ( t ) \middle| A \middle| \psi ( t ) \right\rangle = \left\langle \psi^{\prime} ( 0 ) \middle| U^{\dagger} ( t, 0 ) AU ( t, 0 ) \middle| \psi ( 0 ) \right\rangle . \qquad \text{(6.30)}
```

Here, we have assumed that $`A`$ does not have explicit time dependence. Thus, the time dependence of the matrix element comes only from the fact that the states change in time. However, we can look at the expression on the right-hand side and define a time-dependent operator

<a id="eq-6.31"></a>

```math
A_{H} ( t ) : = U^{\dagger} ( t, 0 ) A_{H} ( 0 ) U ( t, 0 ) , \quad A_{H} ( 0 ) = A, \qquad \text{(6.31)}
```

that acts on states $`| \psi_{H} \rangle`$ := $`| \psi ( 0 ) \rangle`$ that do not evolve in time. Viewing time evolution in this way is referred to as working in the _Heisenberg picture_. Up until now, we have been working in the _Schrödinger picture_, in which the time dependence of matrix elements comes from the time dependence of states $`| \psi ( t ) \rangle`$, and operators without explicit time dependence do not evolve in time. By design, we have

<a id="eq-6.32"></a>

```math
\left\langle \psi_{H}^{\prime} \middle| A_{H} ( t ) \middle| \psi_{H} \right\rangle = \left\langle \psi^{\prime} ( 0 ) \middle| U^{\dagger} ( t, 0 ) AU ( t, 0 ) \middle| \psi ( 0 ) \right\rangle . \qquad \text{(6.32)}
```

<!-- pdf2md:indent -->
We can write an infinitesimal version of Eq. ([6.31](#eq-6.31)) as

<a id="eq-6.33"></a>

```math
\begin{aligned} \frac{d A_{H}}{d t} &= \frac{d}{d t} \left( e^{iHt/ \hbar} A_{H} ( 0 ) e^{- iHt/ \hbar} \right) \\ &= \frac{i}{\hbar} e^{iHt/ \hbar} ( HA_{H} ( 0 ) - A_{H} ( 0 ) H ) e^{- iHt/ \hbar} \\ &= \frac{1}{i \hbar} [ A_{H} ( t ) ,H ] . \end{aligned} \qquad \text{(6.33)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec6.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 36]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p37" href="pdf/MIT8_321F17_lec6.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 37]</sup></a> <sup>Lecture 6 8.321 Quantum Theory I, Fall 2017</sup>

Comparing this with the classical time-evolution expression

<a id="eq-6.34"></a>

```math
\frac{d A}{d t} = \{ A,H \} , \qquad \text{(6.34)}
```

we see that the commutator in quantum mechanics plays a similar role as the Poisson bracket in classical mechanics.

<a id="03-6-3-energy-eigenstates"></a>

## 6.3 Energy Eigenstates

We will now assume that the Hamiltonian $`H`$ corresponds to the energy of the system. Because $`H`$ is Hermitian, we can diagonalize it with a unitary transformation. Let $`| j \rangle`$ be its eigenstates,

<a id="eq-6.35"></a>

```math
H | j \rangle = E_{j} | j \rangle , \qquad \text{(6.35)}
```

which form an orthonormal basis. We call the $`| j \rangle`$ _energy eigenstates_, and the $`E_{j}`$ the corresponding _energy eigenvalues_. An arbitrary state $`| \psi \rangle`$ can be decomposed as

<a id="eq-6.36"></a>

```math
| \psi \rangle = \sum_{j} c_{j} | j \rangle \qquad \text{(6.36)}
```

with

<a id="eq-6.37"></a>

```math
c_{j} = \langle j | \psi \rangle . \qquad \text{(6.37)}
```

<!-- pdf2md:indent -->
Similarly, an arbitrary operator $`A`$ can be decomposed as

<a id="eq-6.38"></a>

```math
A = \sum_{j,j^{\prime}} A_{jj^{\prime}} \left| j \right\rangle \left\langle j^{\prime} \right| . \qquad \text{(6.38)}
```

In the Schrödinger picture, $`A_{jj^{\prime}}`$ is time-independent, and the states evolve as

<a id="eq-6.39"></a>

```math
\begin{aligned} | \psi ( 0 ) \rangle \mapsto | \psi ( t ) \rangle &= e^{- iHt/ \hbar} | \psi ( 0 ) \rangle \\ &= e^{- iHt/ \hbar} \sum_{j} c_{j} | j \rangle \\ &= \sum_{j} c_{j} e^{- iE_{j} t/ \hbar} | j \rangle . \end{aligned} \qquad \text{(6.39)}
```

Thus, we can write

<a id="eq-6.40"></a>

```math
| \psi ( t ) \rangle = \sum_{j} c_{j} ( t ) | j \rangle , \qquad \text{(6.40)}
```

where the coefficients $`c_{j} ( t )`$ evolve in time as

<a id="eq-6.41"></a>

```math
c_{j} ( t ) = c_{j} e^{- iE_{j} t/ \hbar} . \qquad \text{(6.41)}
```

The matrix element of $`A`$ is then

<a id="eq-6.42"></a>

```math
\begin{aligned} \langle \psi ( t ) | A | \psi ( t ) \rangle &= \sum_{j,j^{\prime}} c_{j}^{*} ( t ) c_{j^{\prime}} ( t ) \langle j | A | j^{\prime} \rangle \\ &= \sum_{j,j^{\prime}} c_{j}^{*} ( 0 ) c_{j^{\prime}} ( 0 ) e^{i ( E_{j} - E_{j}^{\prime} ) t/ \hbar} A_{jj^{\prime}} . \end{aligned} \qquad \text{(6.42)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec6.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 37]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p38" href="pdf/MIT8_321F17_lec6.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 38]</sup></a> <sup>Lecture 6 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
In the Heisenberg picture, the states are time-independent, so the $`c_{j}`$ are fixed, while $`A`$ evolves as

<a id="eq-6.43"></a>

```math
\begin{aligned} A \mapsto A ( t ) &= e^{iHt/ \hbar} Ae^{- iHt/ \hbar} \\ &= \sum_{j,j^{\prime}} A_{jj^{\prime}} \left( e^{iH t/ \hbar} \left| j \right\rangle \left\langle j^{\prime} \right| e^{- iHt/ \hbar} \right) \\ &= \sum_{j,j^{\prime}} \left( A_{jj^{\prime}} e^{i ( E_{j} - E_{j}^{\prime} ) t/ \hbar} \right) \left| j \right\rangle \left\langle j^{\prime} \right| . \end{aligned} \qquad \text{(6.43)}
```

The matrix element is then

<a id="eq-6.44"></a>

```math
\langle \psi | A ( t ) | \psi \rangle = \sum_{j,j^{\prime}} c_{j}^{*} c_{j^{\prime}} e^{i ( E_{j} - E_{j \prime} ) t/ \hbar} A_{jj^{\prime}} , \qquad \text{(6.44)}
```

which agrees with the result in the Schrödinger picture.

<a id="04-6-4-example-spin-precession-in-a-magnetic-field"></a>

## 6.4 Example: Spin Precession In a Magnetic Field

Consider a spin-$`\frac{1}{2}`$ moment in a magnetic field, with Hamiltonian

<a id="eq-6.45"></a>

```math
H = - \frac{ge}{2 m} \boldsymbol{S} \cdot \boldsymbol{B} . \qquad \text{(6.45)}
```

Here, $`e`$ is the electric charge, $`m`$ is the mass of the particle, and $`g`$ is the g-factor, which has $`g \approx 2`$ for the electron. Assuming that $`\boldsymbol{B} = B \hat{\boldsymbol{z}}`$, we can write the Hamiltonian as

<a id="eq-6.46"></a>

```math
H = - \frac{ge}{2 m} S^{z} B. \qquad \text{(6.46)}
```

With this assumption, the $`S^{z}`$ eigenstates are also energy eigenstates,

<a id="eq-6.47"></a>

```math
H \left| S_{\pm}^{z} \right\rangle = \mp \frac{ge \hbar B}{4 m} \left| S_{\pm}^{z} \right\rangle \qquad \text{(6.47)}
```

with energy eigenvalues

<a id="eq-6.48"></a>

```math
E_{\pm} = \mp \frac{ge \hbar B}{4 m} . \qquad \text{(6.48)}
```

The energy separation is

<a id="eq-6.49"></a>

```math
\hbar \omega = | E_{+} - E_{-} | = \left| \frac{ge \hbar B}{2 m} \right| . \qquad \text{(6.49)}
```


---

[← Lecture 5 Notes](06-lecture-5-notes.md) · [Contents](00-contents.md) · [Lecture 7 Notes →](08-lecture-7-notes.md)
