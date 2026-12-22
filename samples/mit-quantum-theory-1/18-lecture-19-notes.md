[← Lecture 18 Notes](17-lecture-18-notes.md) · [Contents](00-contents.md) · [Lecture 20 Notes →](19-lecture-20-notes.md)

---

# Lecture 19 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p82" href="pdf/MIT8_321F17_lec19.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 82]</sup></a> <sup>Lecture 19 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-19-nov-15-2017"></a>Lecture 19 (Nov. 15, 2017)

## <a id="s-19-1-rotations"></a>19.1 Rotations

Recall that rotations are transformations of the form $`x_{i} \to R_{ij} x_{j}`$ (using Einstein summation notation), where $`R`$ is an orthogonal matrix, $`R^{T} R = 𝟙`$. This $`R`$ is called a _rotation matrix_. For now, we will restrict to rotations $`R`$ with $`\det R = + 1`$(_orientation-preserving_ or _proper_ rotations).

<!-- pdf2md:indent -->
Every rotation $`R`$ of space corresponds to a unitary operator $`\mathcal{D} ( R )`$ on the Hilbert space, which satisfies

<a id="eq-19.1"></a>

```math
\mathcal{D} ( R_{1} ) \mathcal{D} ( R_{2} ) = \mathcal{D} ( R_{1} R_{2} ) . \qquad \text{(19.1)}
```

We will discuss this composition property more later. A quantum state transforms as $`| \alpha \rangle \to | \alpha_{R} \rangle`$ under this rotation, such that

<a id="eq-19.2"></a>

```math
| \alpha_{R} \rangle = \mathcal{D} ( R ) | \alpha \rangle . \qquad \text{(19.2)}
```

For a vector operator $`V_{i}`$, with $`i = 1 ,\dots ,d`$, we require

<a id="eq-19.3"></a>

```math
\langle \beta_{R} | V_{i} | \alpha_{R} \rangle = R_{ij} \langle \beta | V_{j} | \alpha \rangle . \qquad \text{(19.3)}
```

Expanding the transformed bra and ket, this is

<a id="eq-19.4"></a>

```math
\langle \beta | \mathcal{D}^{\dagger} ( R ) V_{i} \mathcal{D} ( R ) | \alpha \rangle = R_{ij} \langle \beta | V_{j} | \alpha \rangle . \qquad \text{(19.4)}
```

This is true for any states $`| \alpha \rangle , | \beta \rangle`$, which implies that the operators must be equal:

<a id="eq-19.5"></a>

```math
\mathcal{D}^{\dagger} ( R ) V_{i} \mathcal{D} ( R ) = R_{ij} V_{j} \qquad \text{(19.5)}
```

holds as an operator equation.

<!-- pdf2md:indent -->
Consider the infinitesimal rotation $`R = 1 - \omega`$. The orthogonality condition, $`R^{T} R = 𝟙`$, then implies that $`\omega^{T} = - \omega`$. Thus, $`\omega`$ is a real, antisymmetric matrix. We can then expand $`\mathcal{D} ( R )`$ in the form

<a id="eq-19.6"></a>

<!-- pdf2md:fix \mathcal{D} ( R ) \approx 1 - \frac{i}{2 \hbar} \sum_{ij} \omega_{ij} J_{ij} + O \left( \omega^{2} \right) . \qquad \text{(19.6)} -->

```math
\mathcal{D} ( R ) \approx 1 - \frac{i}{2 \hbar} \sum_{ij} \omega_{ij} J_{ij} + \mathcal{O} \left( \omega^{2} \right) . \qquad \text{(19.6)}
```
<!-- mdBun:improved by="Claude" -->

This expansion identifies the objects $`J_{ij} = - J_{ji}`$ as the Hermitian generators of rotations. Note that the antisymmetry of $`J_{ij}`$ follows from the antisymmetry of $`\omega_{ij}`$.

<!-- pdf2md:indent -->
Let us now specialize to three dimensions, $`d = 3`$. In this case, we can write

<a id="eq-19.7"></a>

<!-- pdf2md:fix \mathcal{D} ( R ) = 1 - \frac{i}{\hbar} ( J_{1 2} \omega_{1 2} + J_{2 3} \omega_{2 3} + J_{3 1} \omega_{3 1} ) + O \left( \omega^{2} \right) , \qquad \text{(19.7)} -->

```math
\mathcal{D} ( R ) = 1 - \frac{i}{\hbar} ( J_{1 2} \omega_{1 2} + J_{2 3} \omega_{2 3} + J_{3 1} \omega_{3 1} ) + \mathcal{O} \left( \omega^{2} \right) , \qquad \text{(19.7)}
```
<!-- mdBun:improved by="Claude" -->

where we have used the antisymmetry of $`J_{ij}`$ to group terms. We define

<a id="eq-19.8"></a>

```math
J_{1} : = J_{2 3} , \quad J_{2} : = J_{3 1} , \quad J_{3} : = J_{1 2} , \qquad \text{(19.8)}
```

i.e.,

<a id="eq-19.9"></a>

```math
J_{i} = \frac{1}{2} \epsilon_{ijk} J_{jk} , \qquad \text{(19.9)}
```

where $`\epsilon_{ijk}`$ is the totally antisymmetric symbol with $`\epsilon_{1 2 3}`$ = +1, known as the _Levi–Civita symbol_. We can similarly define

<a id="eq-19.10"></a>

```math
\theta_{1} : = \omega_{2 3} , \quad \theta_{2} : = \omega_{3 1} , \quad \theta_{3} : = \omega_{1 2} , \qquad \text{(19.10)}
```

i.e.,

<a id="eq-19.11"></a>

```math
\theta_{i} = \frac{1}{2} \epsilon_{ijk} \omega_{jk} , \quad \omega_{ij} = \epsilon_{ijk} \theta_{k} . \qquad \text{(19.11)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec19.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 82]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p83" href="pdf/MIT8_321F17_lec19.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 83]</sup></a> <sup>Lecture 19 8.321 Quantum Theory I, Fall 2017</sup>

Then, we have

<a id="eq-19.12"></a>

<!-- pdf2md:fix \mathcal{D} ( R ) = 1 - \frac{i}{\hbar} \theta_{k} J_{k} + O \left( \theta^{2} \right) . \qquad \text{(19.12)} -->

```math
\mathcal{D} ( R ) = 1 - \frac{i}{\hbar} \theta_{k} J_{k} + \mathcal{O} \left( \theta^{2} \right) . \qquad \text{(19.12)}
```
<!-- mdBun:improved by="Claude" -->

<!-- pdf2md:indent -->
Note that

<a id="eq-19.13"></a>

<!-- pdf2md:fix R_{ij} = \delta_{ij} - \epsilon_{ijk} \theta_{k} + O \left( \theta^{2} \right) . \qquad \text{(19.13)} -->

```math
R_{ij} = \delta_{ij} - \epsilon_{ijk} \theta_{k} + \mathcal{O} \left( \theta^{2} \right) . \qquad \text{(19.13)}
```
<!-- mdBun:improved by="Claude" -->

Thus,

<a id="eq-19.14"></a>

```math
x_{i} \to x_{i}^{\prime} = R_{ij} x_{j} = ( \delta_{ij} - \epsilon_{ijk} \theta_{k} ) x_{j} = x_{i} - \epsilon_{ijk} x_{j} \theta_{k} , \qquad \text{(19.14)}
```

i.e.,

<a id="eq-19.15"></a>

```math
\boldsymbol{x} \to \boldsymbol{x}^{\prime} = \boldsymbol{x} + \boldsymbol{\theta} \times \boldsymbol{x} . \qquad \text{(19.15)}
```

Thus, the meaning of $`\boldsymbol{\theta}`$ is that $`\boldsymbol{x}`$ is rotated by an angle $`| \boldsymbol{\theta} |`$ about the $`\boldsymbol{\theta}`$-direction.

<!-- pdf2md:indent -->
We now _define_ $`J_{k}`$ to be the components of the angular momentum. First, we will derive the commutation relations of $`J_{k}`$ with any vector operator $`V_{i}`$. We start with the equation

<a id="eq-19.16"></a>

```math
\mathcal{D}^{\dagger} ( R ) V_{i} \mathcal{D} ( R ) = R_{ij} V_{j} \qquad \text{(19.16)}
```

and take $`R = 1 - \omega`$ with $`\omega`$ infinitesimal. The left-hand side then becomes

<a id="eq-19.17"></a>

```math
\left( 1 + \frac{i\theta_{k} J_{k}}{\hbar} \right) V_{i} \left( 1 - \frac{i\theta_{\ell} J_{\ell}}{\hbar} \right) = V_{i} + \frac{i\theta_{k}}{\hbar} [ J_{k} ,V_{i} ] , \qquad \text{(19.17)}
```

while the right-hand side becomes

<a id="eq-19.18"></a>

```math
R_{ij} V_{j} = V_{i} - \epsilon_{ijk} V_{j} \theta_{k} . \qquad \text{(19.18)}
```

Thus, we conclude that

<a id="eq-19.19"></a>

```math
[ J_{k} ,V_{i} ] = i \hbar \epsilon_{kij} V_{j} . \qquad \text{(19.19)}
```

<!-- pdf2md:indent -->
We can then use a combination of rotations to deduce the angular momentum algebra, via

<a id="eq-19.20"></a>

```math
\mathcal{D} ( R_{1} ) \mathcal{D} ( R_{2} ) = \mathcal{D} ( R_{1} R_{2} ) . \qquad \text{(19.20)}
```

In particular, this composition rule implies that

<a id="eq-19.21"></a>

```math
\mathcal{D} ( R_{\boldsymbol{\phi}} ) \mathcal{D} ( R_{\boldsymbol{\theta}} ) \mathcal{D} \left( R_{\boldsymbol{\phi}}^{- 1} \right) = \mathcal{D} \left( R_{\boldsymbol{\phi}} R_{\boldsymbol{\theta}} R_{\boldsymbol{\phi}}^{- 1} \right) . \qquad \text{(19.21)}
```

The rotation $`R_{\boldsymbol{\phi}} R_{\boldsymbol{\theta}} R_{\boldsymbol{\phi}}^{- 1}`$ can be written as a single rotation $`R_{\boldsymbol{\theta}^{\prime}}`$ for some $`\boldsymbol{\theta}^{\prime}`$. As $`\boldsymbol{\theta}`$ itself is a vector, for $`\boldsymbol{\phi}`$ infinitesimal, we have

<a id="eq-19.22"></a>

```math
\boldsymbol{\theta}^{\prime} = \boldsymbol{\theta} + \boldsymbol{\phi} \times \boldsymbol{\theta} . \qquad \text{(19.22)}
```

If we take $`\boldsymbol{\theta}`$ to be infinitesimal, we have

<a id="eq-19.23"></a>

<!-- pdf2md:fix \mathcal{D} ( R_{\boldsymbol{\theta}} ) = 1 - \frac{i\theta_{k} J_{k}}{\hbar} + O \left( \theta^{2} \right) , \qquad \text{(19.23)} -->

```math
\mathcal{D} ( R_{\boldsymbol{\theta}} ) = 1 - \frac{i\theta_{k} J_{k}}{\hbar} + \mathcal{O} \left( \theta^{2} \right) , \qquad \text{(19.23)}
```
<!-- mdBun:improved by="Claude" -->

so ([19.21](#eq-19.21)) becomes

<a id="eq-19.24"></a>

```math
\theta_{k} \mathcal{D} ( R_{\boldsymbol{\phi}} ) J_{k} \mathcal{D} \left( R_{\boldsymbol{\phi}}^{- 1} \right) = \theta_{k}^{\prime} J_{k} \qquad \text{(19.24)}
```

The left-hand side of this equation, for infinitesimal $`\boldsymbol{\phi}`$ is

<a id="eq-19.25"></a>

```math
\theta_{k} \left( 1 - \frac{i\phi_{j} J_{j}}{\hbar} \right) J_{k} \left( 1 + \frac{i\phi_{\ell} J_{\ell}}{\hbar} \right) = \theta_{k} J_{k} - \frac{i\theta_{k} \phi_{j}}{\hbar} [ J_{j} ,J_{k} ] + \cdots , \qquad \text{(19.25)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec19.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 83]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p84" href="pdf/MIT8_321F17_lec19.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 84]</sup></a> <sup>Lecture 19 8.321 Quantum Theory I, Fall 2017</sup>

while the right-hand side is

<a id="eq-19.26"></a>

```math
\theta_{k} J_{k} + \epsilon_{jk\ell} \phi_{j} \theta_{k} J_{\ell} + \cdots , \qquad \text{(19.26)}
```

which leads us to conclude that

<a id="eq-19.27"></a>

```math
[ J_{i} ,J_{j} ] = i \hbar \epsilon_{ijk} J_{k} . \qquad \text{(19.27)}
```

This is the angular momentum commutation algebra. Note that this matches the commutation relation for a vector operator with the angular momentum operator, so this shows that the angular momentum operator is a vector.

<!-- pdf2md:indent -->
In general, we can write the angular momentum as

<a id="eq-19.28"></a>

```math
\boldsymbol{J} = \boldsymbol{L} + \boldsymbol{S} , \qquad \text{(19.28)}
```

with $`\boldsymbol{L} = \boldsymbol{x} \times \boldsymbol{p}`$ is the orbital angular momentum and $`\boldsymbol{S}`$ is an internal property that commutes with $`\boldsymbol{x} , \boldsymbol{p}`$, etc. We can check that $`\boldsymbol{L}`$ on its own satisfies the angular momentum commutation algebra, so the operator $`\boldsymbol{J}`$ will satisfy the angular momentum algebra if $`\boldsymbol{S}`$ does. The operator $`\boldsymbol{S}`$ is the spin operator.

<!-- pdf2md:indent -->
If the Hamiltonian is rotationally invariant, then $`[ J_{i} ,H ] = 0`$, which implies that

<a id="eq-19.29"></a>

```math
\frac{d J_{i}}{d t} = 0 , \qquad \text{(19.29)}
```

and so angular momentum is conserved.

**19.1.1 Eigensystem of Angular Momentum**

Let us now understand the implications of the commutation algebra

<a id="eq-19.30"></a>

```math
[ J_{i} ,J_{j} ] = i \hbar \epsilon_{ijk} J_{k} . \qquad \text{(19.30)}
```

You will show on the homework that

<a id="eq-19.31"></a>

```math
\left[ \boldsymbol{J}^{2} ,J_{i} \right] = 0 . \qquad \text{(19.31)}
```

This means that we can diagonalize $`\boldsymbol{J}^{2}`$ and one component of the angular momentum, say $`J_{z}`$, simultaneously. We can then label the eigenstates of $`J_{z}`$ by $`| j,m \rangle`$, with

<a id="eq-19.32"></a>

```math
\boldsymbol{J}^{2} | j,m \rangle = a | j,m \rangle , \quad J_{z} | j,m \rangle = b | j,m \rangle , \qquad \text{(19.32)}
```

for some eigenvalues $`a,b`$. The meanings of the values $`j`$ and $`m`$ will become apparent shortly. It is useful to define the _ladder operators_

<a id="eq-19.33"></a>

```math
J_{\pm} = J_{x} \pm iJ_{y} , \qquad \text{(19.33)}
```

which satisfy

<a id="eq-19.34"></a>

```math
[ J_{+} ,J_{-} ] = 2 \hbar J_{z} , \quad [ J_{z} ,J_{\pm} ] = \pm \hbar J_{\pm} , \quad \left[ \boldsymbol{J}^{2} ,J_{\pm} \right] = 0 . \qquad \text{(19.34)}
```

Using these commutation relations, we see that

<a id="eq-19.35"></a>

```math
\begin{aligned} J_{z} ( J_{\pm} | j,m \rangle ) &= ( J_{\pm} J_{z} \pm \hbar J_{\pm} ) | j,m \rangle \\ &= ( b \pm \hbar ) ( J_{\pm} | j,m \rangle ) . \end{aligned} \qquad \text{(19.35)}
```

Thus, $`J_{\pm} | j,m \rangle`$ is also an eigenstates of $`J_{z}`$ with eigenvalue $`b \pm \hbar`$.

<div align="right"><a href="pdf/MIT8_321F17_lec19.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 84]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p85" href="pdf/MIT8_321F17_lec19.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 85]</sup></a> <sup>Lecture 19 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
We can write

<a id="eq-19.36"></a>

<!-- pdf2md:fix \begin{aligned} \boldsymbol{J}^{2} &= J_{x}^{2} + J_{y}^{2} + J_{z}^{2} \\ &= J_{z}^{2} + \frac{1}{2} ( J_{+} J_{-} + J_{-} J_{+} ) \\ &= J_{z}^{2} + \frac{1}{2} \left( J_{+} J_{+}^{\dagger} + JJ_{-&#45;}^{\dagger} \right) , \end{aligned} \qquad \text{(19.36)} -->

```math
\begin{aligned} \boldsymbol{J}^{2} &= J_{x}^{2} + J_{y}^{2} + J_{z}^{2} \\ &= J_{z}^{2} + \frac{1}{2} ( J_{+} J_{-} + J_{-} J_{+} ) \\ &= J_{z}^{2} + \frac{1}{2} \left( J_{+} J_{+}^{\dagger} + J_{-} J_{-}^{\dagger} \right) , \end{aligned} \qquad \text{(19.36)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The last term is J₋J₋†; its two indices had run together.

which tells us that $`\boldsymbol{J}^{2} - J_{z}^{2}`$ is positive semi-definite,

<a id="eq-19.37"></a>

```math
\left\langle j,m \middle| \boldsymbol{J}^{2} - J_{z}^{2} \middle| j,m \right\rangle \geq 0 . \qquad \text{(19.37)}
```

This implies that $`a - b^{2} \geq 0`$ for all eigenstates. For a fixed $`a`$, this means that $`| b |`$ has a maximum value $`b_{\max}`$. This seems to be in conflict with the statement that we can use $`J_{\pm}`$ to raise or lower the eigenvalue arbitrarily. We conclude that at $`b = + b_{\max}`$ the state must be annihilated by $`J_{+}`$, and similarly, at $`b = - b_{\max}`$ the state must be annihilated by $`J_{-}`$.

<!-- pdf2md:indent -->
Call $`|`$ max $`\rangle`$ the state with $`b = + b_{\max}`$. Then, we have

<a id="eq-19.38"></a>

```math
J_{+} | \max \rangle = 0 , \qquad \text{(19.38)}
```

which implies

<a id="eq-19.39"></a>

```math
J_{-} J_{+} | \max \rangle = 0 . \qquad \text{(19.39)}
```

Expanding the ladder operators, this becomes

<a id="eq-19.40"></a>

```math
( J_{x} - iJ_{y} ) ( J_{x} + iJ_{y} ) | \max \rangle = \left( \boldsymbol{J}^{2} - J_{z}^{2} - \hbar J_{z} \right) | \max \rangle = 0 . \qquad \text{(19.40)}
```

This gives us

<a id="eq-19.41"></a>

```math
a - b_{\max}^{2} - \hbar b_{\max} = 0 , \qquad \text{(19.41)}
```

i.e.,

<a id="eq-19.42"></a>

```math
a = b_{\max} ( b_{\max} + \hbar ) . \qquad \text{(19.42)}
```

Repeating this argument for the state $`|`$ min $`\rangle`$ with $`b = - b_{\max}`$ yields the same result.

<!-- pdf2md:indent -->
We now note that, because $`J_{+}`$ increases the eigenvalue $`b`$, and this eigenvalue is bounded above by $`b_{\max}`$, we must be able to reach $`|`$ max $`\rangle`$ from $`|`$ min $`\rangle`$ by repeatedly applying $`J_{+}`$. Say we can reach $`|`$ max $`\rangle`$ from $`|`$ min $`\rangle`$ by $`n`$ applications of $`J_{+}`$. This implies that

<a id="eq-19.43"></a>

```math
b_{\max} = - b_{\max} + n \hbar , \qquad \text{(19.43)}
```

so

<a id="eq-19.44"></a>

```math
b_{\max} = \frac{n \hbar}{2} = j \hbar , \qquad \text{(19.44)}
```

with $`j \in \tfrac{1}{2} \mathbb{Z}`$. We can then read off the eigenvalues for the state $`| j,m \rangle`$,

<a id="eq-19.45"></a>

```math
a = \hbar^{2} j ( j + 1 ) , \quad b = m \hbar , \qquad \text{(19.45)}
```

and see that $`m`$ can take any of the 2$`j + 1`$ values $`- j, - j + 1 ,\dots ,j - 1 ,j`$.


---

[← Lecture 18 Notes](17-lecture-18-notes.md) · [Contents](00-contents.md) · [Lecture 20 Notes →](19-lecture-20-notes.md)
