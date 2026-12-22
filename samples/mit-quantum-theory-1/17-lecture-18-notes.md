[← Lecture 15 Notes](16-lecture-15-notes.md) · [Contents](00-contents.md) · [Lecture 19 Notes →](18-lecture-19-notes.md)

---

# Lecture 18 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p79" href="pdf/MIT8_321F17_lec18.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 79]</sup></a> <sup>Lecture 18 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-18-nov-13-2017"></a>Lecture 18 (Nov. 13, 2017)

## <a id="s-18-1-symmetries-in-quantum-mechanics"></a>18.1 Symmetries in Quantum Mechanics

A symmetry is a physical operation we can perform on the system that leaves the physics unchanged. As an example, consider a free particle,

<a id="eq-18.1"></a>

```math
H_{\text{ free }} = \frac{p^{2}}{2 m} . \qquad \text{(18.1)}
```

This Hamiltonian does not depend on position, so we can translate $`x \to x + a`$. Under this transformation, $`H_{\text{ free }}`$ is unchanged and $`[ x + a,p ] = i \hbar`$, implying that both $`H`$ and the commutation algebra are unchanged. Thus, translation is a symmetry of the free-particle system. This Hamiltonian has several other symmetries. _Inversion_ (or _parity_), given by $`x \to - x,p \to - p`$, preserves $`[ x,p ] = i \hbar`$ and $`H_{\text{ free }}`$, and so is a symmetry. _Time reversal_, which sends $`t \to - t`$, is also a symmetry; we will discuss its realization in quantum mechanics later. The system is also invariant under Galilean transformations, even though Galilean boosts $`p \to p + mv_{0}`$ seem to change the Hamiltonian. Galilean boosts change the phase in the path integral by something that does not depend on the path, so the probabilities do not change, but the amplitudes do; this example is more subtle, and so we will stick to discussions of the other symmetries of the system.

**18.1.1 Symmetry Transformations**

We define a _symmetry operation_ as a linear transformation $`U`$: $`| a \rangle \to | a^{\prime} \rangle`$ such that all results of measurement are preserved. This means that

<a id="eq-18.2"></a>

```math
\left| \langle b^{\prime} | a^{\prime} \rangle \right|^{2} = | \langle b | a \rangle |^{2} \qquad \text{(18.2)}
```

for all $`a, b \in \mathcal{H}`$. From the definition of the primed kets, this gives

<a id="eq-18.3"></a>

```math
\left| \langle b | U^{\dagger} U | a \rangle \right|^{2} = | \langle b | a \rangle |^{2} . \qquad \text{(18.3)}
```

_Wigner’s theorem_ tells us that if $`U`$ satisfies this condition, then $`U`$ must be unitary or anti-unitary; an _anti-unitary_ operator $`\tilde{U}`$ is one that satisfies

<a id="eq-18.4"></a>

```math
\tilde{U} | a \rangle = KU | U \rangle = ( U | a \rangle )^{\dagger} , \qquad \text{(18.4)}
```

where $`K`$ is the complex conjugation operator, and $`U`$ is some unitary operator. If we assume that $`U`$ is linear or _anti-linear_, meaning that

<a id="eq-18.5"></a>

```math
U \left( \sum_{a} c_{a} | a \rangle \right) = \sum_{a} c_{a}^{*} U | a \rangle , \qquad \text{(18.5)}
```

then we can show Wigner’s theorem fairly simply (this will appear on your homework). Wigner’s theorem can be proved without making this assumption, but the proof is more subtle.

**18.1.2 Continuous Symmetries and Conservation Laws**

Consider a symmetry operation described by a unitary operator $`U`$. This is a symmetry of the Hamiltonian if $`H`$ is unchanged by the action of $`U`$, i.e.

<a id="eq-18.6"></a>

```math
H = U^{\dagger} HU, \qquad \text{(18.6)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec18.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 79]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p80" href="pdf/MIT8_321F17_lec18.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 80]</sup></a> <sup>Lecture 18 8.321 Quantum Theory I, Fall 2017</sup>

i.e., $`[ H,U ] = 0`$. If the symmetry transformation can be continuously built up as a series of infinitesimal transformations starting from the identity operator $`𝟙`$, then we call it a _continuous symmetry_. Translation and rotation are examples of continuous symmetries: any translation or rotation can be built up from the identity by doing a sequence of infinitesimal translations or rotations. Symmetries that cannot be built up in this way are called _discrete symmetries_. Parity is an example of a discrete symmetry (in even dimensions, we can construct parity as a rotation, but it is nonetheless possible that the Hamiltonian is symmetric under parity but not rotations, so parity is still discrete).

Let us now consider continuous symmetries. All of the information about a continuous symmetry is contained in its infinitesimal form, because we can always build up a continuous transformation from its infinitesimal version. As we have seen previously, an infinitesimal unitary operator can be expressed in terms of a Hermitian operator: if we expand an infinitesimal unitary operator $`U`$ as

<a id="eq-18.7"></a>

<!-- pdf2md:fix U = 1 - \frac{i\epsilon}{\hbar} G + O \left( \epsilon^{2} \right) , \qquad \text{(18.7)} -->

```math
U = 1 - \frac{i\epsilon}{\hbar} G + \mathcal{O} \left( \epsilon^{2} \right) , \qquad \text{(18.7)}
```
<!-- mdBun:improved by="Claude" -->

then the statement $`U^{\dagger} U = 𝟙`$ implies $`G^{\dagger} = G`$, i.e., $`G`$ is Hermitian. The statement that $`U`$ is a symmetry is $`U^{\dagger} HU = H`$, i.e.,

<a id="eq-18.8"></a>

<!-- pdf2md:fix \left( 1 + \frac{i\epsilon}{\hbar} G + O \left( \epsilon^{2} \right) \right) H \left( 1 - \frac{i\epsilon}{\hbar} G + O \left( \epsilon^{2} \right) \right) = H, \qquad \text{(18.8)} -->

```math
\left( 1 + \frac{i\epsilon}{\hbar} G + \mathcal{O} \left( \epsilon^{2} \right) \right) H \left( 1 - \frac{i\epsilon}{\hbar} G + \mathcal{O} \left( \epsilon^{2} \right) \right) = H, \qquad \text{(18.8)}
```
<!-- mdBun:improved by="Claude" -->

which gives us $`[ G,H ] = 0`$. Because $`G`$ is Hermitian, it corresponds to some observable, and we now have

<a id="eq-18.9"></a>

```math
\frac{d G}{d t} = \frac{1}{i \hbar} [ G,H ] = 0 , \qquad \text{(18.9)}
```

so we see that $`G`$ is conserved. This leads us to the following general statement:

<a id="theorem-4"></a>**Theorem 4** (Noether’s Theorem)**.** _For every continuous symmetry of the Hamiltonian in quantum mechanics, there is a corresponding conserved quantity. Conversely, if some observable_ $`G`$ _is conserved, then_ $`[ G,H ] = 0`$_, and we can define unitary operators_

<a id="eq-18.10"></a>

```math
U ( \theta ) = e^{i\theta G/ \hbar} , \qquad \text{(18.10)}
```

_which will satisfy_ $`U ( \theta )^{\dagger} HU ( \theta ) = H`$_, showing that_ $`U ( \theta )`$ _is a continuous symmetry of the Hamiltonian._

**18.1.3 Translations**

As an example, consider again translation, $`x \to x + a`$. The translation operator is

<a id="eq-18.11"></a>

```math
T ( a ) = e^{- ipa/ \hbar} . \qquad \text{(18.11)}
```

This satisfies $`( T ( a ) )^{\dagger} = ( T ( a ) )^{- 1}`$, i.e., the translation operator is unitary. It has the following properties:

```math
\bullet ( T ( a ) )^{- 1} = T ( - a ) ,
```

```math
\bullet T ( a^{\prime} ) T ( a^{\prime \prime} ) = T ( a^{\prime} + a^{\prime \prime} ) ,
```

```math
\bullet T^{\dagger} ( a ) xT ( a ) = x + a .
```

<div align="right"><a href="pdf/MIT8_321F17_lec18.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 80]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p81" href="pdf/MIT8_321F17_lec18.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 81]</sup></a> <sup>Lecture 18 8.321 Quantum Theory I, Fall 2017</sup>

For infinitesimal $`a`$, we can expand the translation operator as

<a id="eq-18.12"></a>

```math
T ( a ) \approx 1 - \frac{ia}{\hbar} p, \qquad \text{(18.12)}
```

where $`p`$ is the Hermitian _generator_ of $`T ( a )`$. If a system has translation symmetry, then momentum is conserved, from Noether’s theorem. In $`d`$ dimensions, we generalize to translations $`x_{i} \to x_{i} + a_{i}`$, with $`i = 1 ,\dots ,d`$. Then, the unitary translation operator is

<a id="eq-18.13"></a>

```math
T ( \{ a_{i} \} ) = \prod_{i} T_{i} ( a_{i} ) = \prod_{i} e^{- ip_{i} a_{i} / \hbar} . \qquad \text{(18.13)}
```

It is a geometric fact that translations in different directions commute, $`[ T_{i} ( a_{i} ) ,T_{j} ( a_{j} ) ] = 0`$, for all $`i,j`$. This tells us that the Hermitian generators commute, $`[ p_{i} ,p_{j} ] = 0`$, for all $`i,j`$. We can define momentum as the observable that corresponds to the Hermitian generator of translations; then taking $`a`$ to be infinitesimal in the identity

<a id="eq-18.14"></a>

```math
e^{ipa/ \hbar} xe^{- ipa/ \hbar} = x + a \qquad \text{(18.14)}
```

gives us the commutation relation $`[ x,p ] = i \hbar`$.

**18.1.4 Time Translations**

For a closed system, time translation is a symmetry, and the corresponding unitary operator is the time-evolution operator,

<a id="eq-18.15"></a>

```math
U ( t ) = e^{- iHt/ \hbar} . \qquad \text{(18.15)}
```

The Hamiltonian $`H`$ is the generator of this symmetry, and so the fact that the system is invariant under time translation implies the conservation of energy,

<a id="eq-18.16"></a>

```math
\frac{d H}{d t} = 0 . \qquad \text{(18.16)}
```

**18.1.5 Rotations**

If we have a $`d`$-dimensional system with position coordinate $`x_{i}`$, then a rotation is given by

<a id="eq-18.17"></a>

```math
x_{i} \to x_{i}^{\prime} = \sum_{j = 1}^{d} R_{ij} x_{j} = R_{ij} x_{j} , \qquad \text{(18.17)}
```

such that the scalar product is preserved,

<a id="eq-18.18"></a>

```math
\boldsymbol{x} \cdot \boldsymbol{y} = \boldsymbol{x}^{\prime} \cdot \boldsymbol{y}^{\prime} . \qquad \text{(18.18)}
```

Here we are using the Einstein summation convention that repeated indices are summed over. The preservation of the scalar product can be written as

<a id="eq-18.19"></a>

```math
R_{ij} R_{ik} x_{j} y_{k} = x_{i} y_{i} , \qquad \text{(18.19)}
```

which implies

<a id="eq-18.20"></a>

```math
R_{ij} R_{ik} = \delta_{jk} , \qquad \text{(18.20)}
```

i.e., $`RR^{T} = 𝟙`$. That is, $`R`$ is an orthogonal matrix.

The orthogonality condition, $`RR^{T} = 𝟙`$, implies that $`( \det R )^{2} = 1`$, meaning that $`\det R = \pm 1 .`$ We see then that there are two classes of rotations. Matrices with $`\det R = - 1`$ are not continuously connected to the identity; they involve inversions $`x_{i} \to - x_{i}`$ combined with an ordinary (orientation-preserving) rotation. (Note that in even dimensions, parity is orientation-preserving.) For now, we will stick to considering rotations $`R`$ that have $`\det R`$ = +1. Each rotation $`R`$ is represented in quantum mechanics by a unitary operator $`\mathcal{D} ( R )`$ that acts on the system’s Hilbert space.


---

[← Lecture 15 Notes](16-lecture-15-notes.md) · [Contents](00-contents.md) · [Lecture 19 Notes →](18-lecture-19-notes.md)
